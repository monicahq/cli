// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A mock Monica, an empty configuration directory, and the `monica` command pointed at both.

#![expect(
    dead_code,
    reason = "each test file uses some of these helpers, never all"
)]

use std::path::Path;

use assert_cmd::Command;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The key every test signs in with; it must appear in no output.
pub(crate) const CANARY: &str = "sk-canary-dunder-mifflin";

/// The variables the CLI reads, removed so the developer's own never reach a test.
const VARIABLES: [&str; 7] = [
    "MONICA_URL",
    "MONICA_API_KEY",
    "MONICA_PROFILE",
    "MONICA_VAULT",
    "MONICA_CONFIG_DIR",
    "NO_COLOR",
    "COLUMNS",
];

/// A mock Monica and a configuration directory of its own.
pub(crate) struct Monica {
    pub(crate) server: MockServer,
    pub(crate) directory: tempfile::TempDir,
}

impl Monica {
    pub(crate) async fn start() -> Self {
        Self {
            server: MockServer::start().await,
            directory: tempfile::tempdir().unwrap(),
        }
    }

    /// Answers `GET /api/v1/{route}` with a fixture of `tests/fixtures`, to the canary key only.
    pub(crate) async fn answers(&self, route: &str, fixture: &str) {
        let body = self::fixture(fixture);
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/{route}")))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "application/json"))
            .mount(&self.server)
            .await;
    }

    /// Answers `{verb} /api/v1/{route}` with `status` and a fixture, or no body, to the canary key
    /// only, and fails the test unless it is called exactly `times` times.
    pub(crate) async fn accepts(
        &self,
        verb: &str,
        route: &str,
        status: u16,
        fixture: Option<&str>,
        times: u64,
    ) {
        let mut answer = ResponseTemplate::new(status);
        if let Some(fixture) = fixture {
            answer = answer.set_body_raw(self::fixture(fixture), "application/json");
        }
        Mock::given(method(verb))
            .and(path(format!("/api/v1/{route}")))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .respond_with(answer)
            .expect(times)
            .mount(&self.server)
            .await;
    }

    /// The body of the first request Monica received, empty when it received none.
    pub(crate) async fn received_body(&self) -> Vec<u8> {
        self.server
            .received_requests()
            .await
            .unwrap_or_default()
            .into_iter()
            .next()
            .map(|request| request.body)
            .unwrap_or_default()
    }

    /// The query of the first request Monica received, as `key=value` pairs in order.
    pub(crate) async fn received_query(&self) -> Vec<(String, String)> {
        self.server
            .received_requests()
            .await
            .unwrap_or_default()
            .into_iter()
            .next()
            .map(|request| request.url.query_pairs().into_owned().collect())
            .unwrap_or_default()
    }

    /// The process, with the canary key, this instance and this directory. The rest of the
    /// environment stays: Windows needs it to open a socket, and coverage to record the run.
    pub(crate) fn process(&self) -> std::process::Command {
        let mut process = std::process::Command::new(env!("CARGO_BIN_EXE_monica"));
        for variable in VARIABLES {
            process.env_remove(variable);
        }
        process
            .env("MONICA_URL", self.server.uri())
            .env("MONICA_API_KEY", CANARY)
            .env("MONICA_CONFIG_DIR", self.directory.path());

        process
    }

    /// [`Self::process`], ready for assertions.
    pub(crate) fn command(&self) -> Command {
        Command::from_std(self.process())
    }

    /// Writes a configuration file, as `monica` itself would.
    pub(crate) fn configure(&self, toml: &str) {
        std::fs::write(self.directory.path().join("config.toml"), toml).unwrap();
    }

    /// The configuration file the command left behind, empty when there is none.
    pub(crate) fn configuration(&self) -> String {
        std::fs::read_to_string(self.directory.path().join("config.toml")).unwrap_or_default()
    }
}

/// A fixture of `tests/fixtures`, a real answer of Monica.
pub(crate) fn fixture(name: &str) -> String {
    std::fs::read_to_string(Path::new("tests/fixtures").join(name)).unwrap()
}

/// Fails when the canary key appears in what the command printed.
pub(crate) fn assert_no_key(output: &std::process::Output) {
    let printed = [output.stdout.as_slice(), output.stderr.as_slice()].concat();

    assert!(
        !String::from_utf8_lossy(&printed).contains(CANARY),
        "the key was printed"
    );
}
