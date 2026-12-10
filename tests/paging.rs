// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `--all` over 10,000 records: every page once, in order, each written as it arrives.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::Monica;
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, Request, Respond, ResponseTemplate};

const RECORDS: u64 = 10_000;
const LAST_PAGE: u64 = 100;

/// The contacts of a vault holding 10,000 of them, built from the first record of a real answer,
/// optionally failing on one page.
struct Pages {
    record: Value,
    failing_page: Option<u64>,
}

impl Pages {
    fn new(failing_page: Option<u64>) -> Self {
        let answer: Value = serde_json::from_str(&common::fixture("contacts.json")).unwrap();
        Self {
            record: answer.pointer("/data/0").unwrap().clone(),
            failing_page,
        }
    }
}

impl Respond for Pages {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let query = |key: &str| {
            request
                .url
                .query_pairs()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.parse::<u64>().unwrap())
                .unwrap()
        };
        let (page, per_page) = (query("page"), query("per_page"));
        if self.failing_page == Some(page) {
            return ResponseTemplate::new(500);
        }
        let first = (page - 1) * per_page;
        let records: Vec<Value> = (first..(first + per_page).min(RECORDS))
            .map(|number| {
                let mut record = self.record.clone();
                *record.get_mut("id").unwrap() = json!(format!("contact-{number:05}"));
                record
            })
            .collect();

        ResponseTemplate::new(200).set_body_json(json!({
            "data": records,
            "meta": {"page": page, "per_page": per_page, "total": RECORDS},
        }))
    }
}

async fn serve(monica: &Monica, failing_page: Option<u64>) {
    Mock::given(method("GET"))
        .and(path("/api/v1/vaults/dunder-mifflin/contacts"))
        .respond_with(Pages::new(failing_page))
        .mount(&monica.server)
        .await;
}

#[tokio::test]
async fn it_writes_every_record_of_every_page_once_in_order() {
    let monica = Monica::start().await;
    serve(&monica, None).await;

    let output = monica
        .command()
        .args([
            "contacts",
            "list",
            "--all",
            "--json",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let ids: Vec<&str> = printed
        .iter()
        .map(|record| record.get("id").and_then(Value::as_str).unwrap())
        .collect();
    let expected: Vec<String> = (0..RECORDS).map(|n| format!("contact-{n:05}")).collect();
    assert_eq!(ids, expected);
    let requests = monica.server.received_requests().await.unwrap();
    assert_eq!(u64::try_from(requests.len()).unwrap(), LAST_PAGE);
}

#[tokio::test]
async fn it_writes_each_page_before_it_asks_for_the_next() {
    let monica = Monica::start().await;
    serve(&monica, Some(LAST_PAGE)).await;

    let output = monica
        .command()
        .args([
            "contacts",
            "list",
            "--all",
            "--json",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(7));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with('['));
    assert!(printed.contains("\"contact-09899\""));
    assert!(!printed.contains("\"contact-09900\""));
}

#[tokio::test]
async fn it_draws_one_table_with_one_header_over_every_page() {
    let monica = Monica::start().await;
    serve(&monica, None).await;

    let output = monica
        .command()
        .args(["contacts", "list", "--all", "--vault", "dunder-mifflin"])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let header = printed.lines().next().unwrap();
    assert_eq!(printed.lines().filter(|line| *line == header).count(), 1);
    assert_eq!(
        printed
            .lines()
            .filter(|line| line.contains("contact-"))
            .count(),
        10_000
    );
}
