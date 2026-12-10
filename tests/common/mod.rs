// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A mock Monica, an empty configuration directory, and the `monica` command pointed at both.

use std::path::Path;

use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin_cmd;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The key every test signs in with; it must appear in no output.
pub(crate) const CANARY: &str = "sk-canary-dunder-mifflin";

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
        let body = std::fs::read_to_string(Path::new("tests/fixtures").join(fixture)).unwrap();
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/{route}")))
            .and(header("authorization", format!("Bearer {CANARY}").as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "application/json"))
            .mount(&self.server)
            .await;
    }

    /// The command, with the canary key, this instance, this directory, and nothing from the real environment.
    pub(crate) fn command(&self) -> Command {
        let mut command = cargo_bin_cmd!("monica");
        command
            .env_clear()
            .env("MONICA_URL", self.server.uri())
            .env("MONICA_API_KEY", CANARY)
            .env("MONICA_CONFIG_DIR", self.directory.path());

        command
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

/// Fails when the canary key appears in what the command printed.
pub(crate) fn assert_no_key(output: &std::process::Output) {
    let printed = [output.stdout.as_slice(), output.stderr.as_slice()].concat();

    assert!(
        !String::from_utf8_lossy(&printed).contains(CANARY),
        "the key was printed"
    );
}
