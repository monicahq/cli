// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one HTTP client of the process: TLS, timeouts, no redirects, retries of reads only.

use std::time::{Duration, Instant};

use reqwest::header::{
    ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue, LOCATION, RETRY_AFTER,
};
use reqwest::{Method, StatusCode};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::{Map, Value};
use url::Url;

use super::Error;
use crate::config::InstanceUrl;
use crate::output;
use crate::output::messages;
use crate::output::sanitize::{Lines, sanitize};

/// The largest answer read, so a broken or hostile server cannot exhaust memory.
const BODY_LIMIT: usize = 32 * 1024 * 1024;
/// How many times a read is sent again after a 429, 502, 503 or 504.
const RETRIES: u32 = 3;
/// The longest wait before a new attempt; a longer `Retry-After` ends the attempts.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// The first wait when the API names none; it doubles at each attempt.
const FIRST_WAIT: Duration = Duration::from_secs(1);
/// The header naming the request in Monica's integration activity.
const REQUEST_ID: &str = "x-request-id";
/// The largest page the API answers; `--all` asks for it unless `--limit` says otherwise.
pub(crate) const LARGEST_PAGE: u32 = 100;
/// Sent with every request.
const USER_AGENT: &str = concat!("monica-cli/", env!("CARGO_PKG_VERSION"));

/// The page and the page size a list command asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Paging {
    /// The page asked for; the API's first when none.
    pub(crate) page: Option<u32>,
    /// The page size, sent as `per_page`; the API's default when none.
    pub(crate) limit: Option<u32>,
    /// Whether every page is read, one after the other.
    pub(crate) all: bool,
}

/// A client bound to one instance and one key.
pub(crate) struct Client {
    http: reqwest::Client,
    base: Url,
    authorization: HeaderValue,
    trace: bool,
    first_wait: Duration,
    body_limit: usize,
}

/// What came back from one request, before it is decoded.
struct Reply {
    status: StatusCode,
    request_id: Option<String>,
    location: Option<String>,
    retry_after: Option<Duration>,
    body: Vec<u8>,
}

/// The refusal body of a 4xx.
#[derive(Debug, Default, Deserialize)]
struct Refusal {
    #[serde(default)]
    message: String,
    #[serde(default)]
    errors: Map<String, Value>,
}

impl Client {
    /// Builds the client; `trace` prints one line per request on stderr, as `--verbose` asks.
    pub(crate) fn new(
        instance: &InstanceUrl,
        key: &SecretString,
        trace: bool,
    ) -> Result<Self, Error> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .referer(false)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(network_error)?;

        let mut bearer = b"Bearer ".to_vec();
        bearer.extend_from_slice(key.expose_secret().as_bytes());
        let authorization = HeaderValue::from_bytes(&bearer);
        bearer.fill(0);
        let mut authorization = authorization.map_err(|_| Error::Unauthenticated)?;
        authorization.set_sensitive(true);

        Ok(Self {
            http,
            base: instance.api_base(),
            authorization,
            trace,
            first_wait: FIRST_WAIT,
            body_limit: BODY_LIMIT,
        })
    }

    /// Reads a resource, sending the request again on 429, 502, 503 and 504.
    pub(crate) async fn get(
        &self,
        segments: &[&str],
        query: &[(&str, &str)],
    ) -> Result<Value, Error> {
        let url = self.url(segments, query);
        let mut attempt = 0;
        loop {
            let reply = self.execute(Method::GET, &url, None).await?;
            if attempt < RETRIES
                && is_retryable(reply.status)
                && let Some(wait) = self.wait(&reply, attempt)
            {
                tokio::time::sleep(wait).await;
                attempt += 1;
                continue;
            }

            return decode(reply);
        }
    }

    /// Reads one page of a list.
    pub(crate) async fn page(
        &self,
        segments: &[&str],
        query: &[(&str, &str)],
        page: u32,
        limit: Option<u32>,
    ) -> Result<Value, Error> {
        let page = page.to_string();
        let limit = limit.map(|limit| limit.to_string());
        let mut paged: Vec<(&str, &str)> = query.to_vec();
        paged.push(("page", &page));
        if let Some(limit) = &limit {
            paged.push(("per_page", limit));
        }

        self.get(segments, &paged).await
    }

    /// Creates a record from a JSON body. Never sent twice: the API has no idempotency key.
    pub(crate) async fn post(&self, segments: &[&str], body: Vec<u8>) -> Result<Value, Error> {
        self.write(Method::POST, segments, Some(body)).await
    }

    /// Changes a record from a JSON body. Never sent twice.
    pub(crate) async fn put(&self, segments: &[&str], body: Vec<u8>) -> Result<Value, Error> {
        self.write(Method::PUT, segments, Some(body)).await
    }

    /// Deletes a record. Never sent twice.
    pub(crate) async fn delete(&self, segments: &[&str]) -> Result<Value, Error> {
        self.write(Method::DELETE, segments, None).await
    }

    async fn write(
        &self,
        method: Method,
        segments: &[&str],
        body: Option<Vec<u8>>,
    ) -> Result<Value, Error> {
        let url = self.url(segments, &[]);

        decode(self.execute(method, &url, body).await?)
    }

    fn url(&self, segments: &[&str], query: &[(&str, &str)]) -> Url {
        let mut url = self.base.clone();
        if let Ok(mut path) = url.path_segments_mut() {
            path.pop_if_empty().extend(segments);
        }
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }

        url
    }

    async fn execute(
        &self,
        method: Method,
        url: &Url,
        body: Option<Vec<u8>>,
    ) -> Result<Reply, Error> {
        let started = Instant::now();
        let mut request = self
            .http
            .request(method.clone(), url.clone())
            .header(ACCEPT, "application/json")
            .header(AUTHORIZATION, self.authorization.clone());
        if let Some(body) = body {
            request = request.header(CONTENT_TYPE, "application/json").body(body);
        }
        let mut response = request.send().await.map_err(network_error)?;

        let status = response.status();
        let headers = response.headers();
        let request_id = header_text(headers, REQUEST_ID);
        let location = header_text(headers, LOCATION.as_str());
        let retry_after = header_text(headers, RETRY_AFTER.as_str())
            .and_then(|seconds| seconds.trim().parse().ok())
            .map(Duration::from_secs);

        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(network_error)? {
            if body.len() + chunk.len() > self.body_limit {
                return Err(Error::BodyTooLarge);
            }
            body.extend_from_slice(&chunk);
        }

        if self.trace {
            output::diagnostic(&messages::request_trace(
                method.as_str(),
                url.path(),
                status.as_u16(),
                started.elapsed().as_millis(),
                request_id.as_deref(),
            ));
        }

        Ok(Reply {
            status,
            request_id,
            location,
            retry_after,
            body,
        })
    }

    fn wait(&self, reply: &Reply, attempt: u32) -> Option<Duration> {
        let wait = reply
            .retry_after
            .unwrap_or_else(|| self.first_wait * 2_u32.saturating_pow(attempt));

        (wait <= LONGEST_WAIT).then_some(wait)
    }
}

fn is_retryable(status: StatusCode) -> bool {
    matches!(status.as_u16(), 429 | 502 | 503 | 504)
}

/// A header as text, neutralised: it reaches messages and the terminal.
fn header_text(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(|value| sanitize(value, Lines::Single).into_owned())
}

/// Turns a transport failure into an error that names no URL, so no query value leaks.
fn network_error(error: reqwest::Error) -> Error {
    let error = error.without_url();
    let reason = if error.is_timeout() {
        messages::NETWORK_TIMEOUT.to_owned()
    } else if error.is_connect() {
        messages::NETWORK_CONNECTION.to_owned()
    } else {
        error.to_string()
    };

    Error::Network { reason }
}

fn decode(reply: Reply) -> Result<Value, Error> {
    let status = reply.status.as_u16();
    match status {
        200..=299 if reply.body.is_empty() => Ok(Value::Null),
        200..=299 => serde_json::from_slice(&reply.body).map_err(|_| Error::UnreadableAnswer),
        300..=399 => Err(Error::Redirected {
            location: reply.location.unwrap_or_default(),
        }),
        401 => Err(Error::Unauthenticated),
        403 => Err(Error::PermissionDenied),
        404 => Err(Error::NotFound),
        422 => {
            let refusal: Refusal = serde_json::from_slice(&reply.body).unwrap_or_default();
            Err(Error::Validation {
                message: refusal.message,
                fields: refusal.errors,
            })
        }
        429 => Err(Error::RateLimited),
        400..=499 => Err(Error::Refused { status }),
        _ => Err(Error::Server {
            status,
            request_id: reply.request_id,
        }),
    }
}

/// Whether a list answer says more pages follow the one just read.
pub(crate) fn has_more_pages(body: &Value, page: u32) -> bool {
    let meta = body.get("meta");
    let per_page = meta
        .and_then(|meta| meta.get("per_page"))
        .and_then(Value::as_u64);
    let total = meta
        .and_then(|meta| meta.get("total"))
        .and_then(Value::as_u64);
    let records = body
        .get("data")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);

    match (per_page, total) {
        (Some(per_page), Some(total)) if records > 0 => u64::from(page) * per_page < total,
        _ => false,
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{body_string, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    const CANARY: &str = "sk-canary-dunder-mifflin";

    fn client(server: &MockServer) -> Client {
        let instance = InstanceUrl::parse(&server.uri()).unwrap();
        let mut client = Client::new(&instance, &SecretString::from(CANARY), false).unwrap();
        client.first_wait = Duration::ZERO;

        client
    }

    #[tokio::test]
    async fn it_sends_the_key_and_asks_for_json() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/vaults/dunder-mifflin"))
            .and(header("authorization", "Bearer sk-canary-dunder-mifflin"))
            .and(header("accept", "application/json"))
            .and(header("user-agent", USER_AGENT))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {"id": "1"}})))
            .expect(1)
            .mount(&server)
            .await;

        let body = client(&server)
            .get(&["vaults", "dunder-mifflin"], &[])
            .await
            .unwrap();

        assert_eq!(body, json!({"data": {"id": "1"}}));
    }

    #[tokio::test]
    async fn it_encodes_an_identifier_so_it_stays_one_segment() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/vaults/..%2Fme"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
            .expect(1)
            .mount(&server)
            .await;

        let body = client(&server).get(&["vaults", "../me"], &[]).await;

        assert!(body.is_ok());
    }

    #[tokio::test]
    async fn it_sends_the_page_and_the_page_size() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/vaults"))
            .and(query_param("page", "2"))
            .and(query_param("per_page", "10"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [], "meta": {}})))
            .expect(1)
            .mount(&server)
            .await;

        let body = client(&server).page(&["vaults"], &[], 2, Some(10)).await;

        assert!(body.is_ok());
    }

    #[test]
    fn it_reads_at_most_32_mebibytes() {
        assert_eq!(BODY_LIMIT, 33_554_432);
    }

    #[tokio::test]
    async fn it_reads_an_answer_of_exactly_the_limit() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(format!("\"{}\"", "x".repeat(1022))),
            )
            .mount(&server)
            .await;
        let mut client = client(&server);
        client.body_limit = 1024;

        let body = client.get(&["vaults"], &[]).await;

        assert!(body.is_ok());
    }

    #[tokio::test]
    async fn it_answers_nothing_for_an_empty_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let body = client(&server).get(&["vaults"], &[]).await.unwrap();

        assert_eq!(body, Value::Null);
    }

    #[test]
    fn it_doubles_the_wait_at_each_attempt_when_the_api_names_none() {
        let instance = InstanceUrl::parse("https://monica.dundermifflin.com").unwrap();
        let client = Client::new(&instance, &SecretString::from(CANARY), false).unwrap();
        let reply = Reply {
            status: StatusCode::SERVICE_UNAVAILABLE,
            request_id: None,
            location: None,
            retry_after: None,
            body: Vec::new(),
        };

        assert_eq!(client.wait(&reply, 0), Some(Duration::from_secs(1)));
        assert_eq!(client.wait(&reply, 2), Some(Duration::from_secs(4)));
        assert_eq!(client.wait(&reply, 6), None);
    }

    #[tokio::test]
    async fn it_reads_again_after_a_503() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(503))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
            .expect(1)
            .mount(&server)
            .await;

        let body = client(&server).get(&["vaults"], &[]).await.unwrap();

        assert_eq!(body, json!({"data": []}));
    }

    #[tokio::test]
    async fn it_never_sends_a_write_twice() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(503))
            .expect(1)
            .mount(&server)
            .await;

        let error = client(&server)
            .post(&["vaults", "dunder-mifflin", "contacts"], b"{}".to_vec())
            .await
            .err();

        assert_eq!(error.map(|error| error.exit_code()), Some(7));
    }

    #[tokio::test]
    async fn it_sends_the_body_of_a_write_as_json() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path(
                "/api/v1/vaults/dunder-mifflin/contacts/pam-beesly/name",
            ))
            .and(header("content-type", "application/json"))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .and(body_string(r#"{"nickname":null}"#))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
            .expect(1)
            .mount(&server)
            .await;

        let body = client(&server)
            .put(
                &["vaults", "dunder-mifflin", "contacts", "pam-beesly", "name"],
                br#"{"nickname":null}"#.to_vec(),
            )
            .await
            .unwrap();

        assert_eq!(body, json!({"data": {}}));
    }

    #[tokio::test]
    async fn it_deletes_without_a_body() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(
                "/api/v1/vaults/dunder-mifflin/contacts/pam-beesly/relationships/7c1e",
            ))
            .and(body_string(""))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let body = client(&server)
            .delete(&[
                "vaults",
                "dunder-mifflin",
                "contacts",
                "pam-beesly",
                "relationships",
                "7c1e",
            ])
            .await
            .unwrap();

        assert_eq!(body, Value::Null);
    }

    #[tokio::test]
    async fn it_gives_up_after_three_new_attempts() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(502).insert_header("x-request-id", "01JREQ"))
            .up_to_n_times(4)
            .expect(4)
            .mount(&server)
            .await;

        let error = client(&server).get(&["vaults"], &[]).await.unwrap_err();

        assert!(matches!(
            error,
            Error::Server { status: 502, request_id: Some(ref id) } if id == "01JREQ"
        ));
        assert_eq!(error.exit_code(), 7);
    }

    #[tokio::test]
    async fn it_stops_when_the_api_asks_for_a_wait_longer_than_a_minute() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "3600"))
            .expect(1)
            .mount(&server)
            .await;

        let error = client(&server).get(&["vaults"], &[]).await.unwrap_err();

        assert!(matches!(error, Error::RateLimited));
        assert_eq!(error.exit_code(), 8);
    }

    #[tokio::test]
    async fn it_does_not_follow_a_redirect() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(302)
                    .insert_header("location", "https://stamford.example/api"),
            )
            .expect(1)
            .mount(&server)
            .await;

        let error = client(&server).get(&["vaults"], &[]).await.unwrap_err();

        assert!(matches!(
            error,
            Error::Redirected { ref location } if location == "https://stamford.example/api"
        ));
        assert_eq!(error.exit_code(), 7);
    }

    #[tokio::test]
    async fn it_maps_each_refusal_to_its_exit_code() {
        for (status, code) in [(401, 3), (403, 4), (404, 5), (400, 1), (500, 7)] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(
                    ResponseTemplate::new(status).set_body_json(json!({"message": "No."})),
                )
                .mount(&server)
                .await;

            let error = client(&server).get(&["vaults"], &[]).await.unwrap_err();

            assert_eq!(error.exit_code(), code, "{status}");
        }
    }

    #[tokio::test]
    async fn it_keeps_the_fields_a_422_refused() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(422).set_body_json(json!({
                "message": "The name field is required.",
                "errors": {"name": ["The name field is required."]}
            })))
            .mount(&server)
            .await;

        let error = client(&server).get(&["vaults"], &[]).await.unwrap_err();

        assert_eq!(error.exit_code(), 6);
        assert_eq!(
            error.fields().unwrap().get("name"),
            Some(&json!(["The name field is required."]))
        );
        assert_eq!(
            error.to_string(),
            "Monica refused the request:\n  name: The name field is required."
        );
    }

    #[tokio::test]
    async fn it_refuses_an_answer_above_the_limit() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("x".repeat(2048)))
            .mount(&server)
            .await;
        let mut client = client(&server);
        client.body_limit = 1024;

        let error = client.get(&["vaults"], &[]).await.unwrap_err();

        assert!(matches!(error, Error::BodyTooLarge));
    }

    #[tokio::test]
    async fn it_refuses_an_answer_that_is_not_json() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html>Scranton</html>"))
            .mount(&server)
            .await;

        let error = client(&server).get(&["vaults"], &[]).await.unwrap_err();

        assert!(matches!(error, Error::UnreadableAnswer));
    }

    #[tokio::test]
    async fn it_names_no_url_when_the_instance_cannot_be_reached() {
        let instance = InstanceUrl::parse("http://127.0.0.1:9").unwrap();
        let client = Client::new(&instance, &SecretString::from(CANARY), false).unwrap();

        let error = client
            .get(&["contacts"], &[("query", "Holly Flax")])
            .await
            .unwrap_err();

        assert_eq!(error.exit_code(), 7);
        assert!(!error.to_string().contains("Holly"));
        assert!(!error.to_string().contains("127.0.0.1"));
    }

    #[test]
    fn it_reads_more_pages_until_the_total_is_reached() {
        let first = json!({"data": [1, 2], "meta": {"page": 1, "per_page": 2, "total": 3}});
        let last = json!({"data": [3], "meta": {"page": 2, "per_page": 2, "total": 3}});
        let unpaged = json!({"data": [1, 2]});
        let emptied = json!({"data": [], "meta": {"page": 1, "per_page": 2, "total": 3}});
        let exact = json!({"data": [1, 2], "meta": {"page": 1, "per_page": 2, "total": 2}});

        assert!(has_more_pages(&first, 1));
        assert!(!has_more_pages(&last, 2));
        assert!(!has_more_pages(&unpaged, 1));
        assert!(!has_more_pages(&emptied, 1));
        assert!(!has_more_pages(&exact, 1));
    }
}
