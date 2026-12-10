// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica auth` and `monica profiles`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{Monica, assert_no_key};
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use serde_json::Value;
use wiremock::matchers::method;
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn it_exits_with_code_3_and_stores_nothing_when_the_key_is_refused() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(serde_json::json!({"message": "Unauthenticated."})),
        )
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["auth", "login", "--no-interaction"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(3));
    assert_no_key(&output);
    assert_eq!(monica.configuration(), "");
}

#[tokio::test]
async fn it_exits_with_code_2_when_signing_in_without_a_terminal_or_a_key() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .env_remove("MONICA_API_KEY")
        .args(["auth", "login"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("MONICA_API_KEY"));
}

#[tokio::test]
async fn it_refuses_plain_http_to_another_host() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .env("MONICA_URL", "http://scranton.example")
        .args(["auth", "status"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_shows_who_the_key_belongs_to() {
    let monica = Monica::start().await;
    monica.answers("me", "me.json").await;

    let output = monica.command().args(["auth", "status"]).output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.contains("Michael Scott"));
    assert!(printed.contains("from MONICA_API_KEY"));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_shows_the_status_as_json() {
    let monica = Monica::start().await;
    monica.answers("me", "me.json").await;

    let output = monica
        .command()
        .args(["auth", "status", "--json"])
        .output()
        .unwrap();

    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status.get("profile"), Some(&Value::from("default")));
    assert_eq!(
        status.pointer("/user/attributes/email"),
        Some(&Value::from("michael.scott@dundermifflin.com"))
    );
    assert_eq!(status.get("key"), Some(&Value::from("environment")));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_exits_with_code_3_when_nobody_is_signed_in() {
    let monica = Monica::start().await;

    monica
        .command()
        .env_remove("MONICA_API_KEY")
        .env_remove("MONICA_URL")
        .args(["auth", "status"])
        .assert()
        .code(3)
        .stdout("")
        .stderr(contains("monica auth login"));
}

#[tokio::test]
async fn it_names_the_request_in_verbose_mode_without_the_key() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-request-id", "01JSCRANTON")
                .set_body_raw(
                    std::fs::read_to_string("tests/fixtures/me.json").unwrap(),
                    "application/json",
                ),
        )
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["auth", "status", "--verbose"])
        .output()
        .unwrap();

    let diagnostics = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostics.contains("GET /api/v1/me 200"));
    assert!(diagnostics.contains("01JSCRANTON"));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_lists_the_profiles_as_json() {
    let monica = Monica::start().await;
    monica.configure(
        "active_profile = \"work\"\n\n[profiles.work]\nurl = \"https://monica.dundermifflin.com\"\nvault = \"9d4f1c2e-7b3a-4f88-9a2d-6c1e5b0f7a31\"\n\n[profiles.home]\nurl = \"https://my.monicahq.com\"\n",
    );

    let output = monica
        .command()
        .args(["profiles", "list", "--json"])
        .output()
        .unwrap();

    let profiles: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(profiles.pointer("/0/name"), Some(&Value::from("home")));
    assert_eq!(profiles.pointer("/0/active"), Some(&Value::from(false)));
    assert_eq!(profiles.pointer("/1/name"), Some(&Value::from("work")));
    assert_eq!(profiles.pointer("/1/active"), Some(&Value::from(true)));
}

#[tokio::test]
async fn it_switches_to_another_profile() {
    let monica = Monica::start().await;
    monica.configure("active_profile = \"work\"\n\n[profiles.work]\nurl = \"https://monica.dundermifflin.com\"\n\n[profiles.home]\nurl = \"https://my.monicahq.com\"\n");

    monica
        .command()
        .args(["profiles", "switch", "home"])
        .assert()
        .success()
        .stdout("");

    assert!(monica.configuration().contains("active_profile = \"home\""));
}

#[tokio::test]
async fn it_exits_with_code_2_when_switching_to_a_profile_that_does_not_exist() {
    let monica = Monica::start().await;

    monica
        .command()
        .args(["profiles", "switch", "sabre"])
        .assert()
        .code(2)
        .stderr(contains("sabre").and(contains("monica profiles list")));
}

#[tokio::test]
async fn it_marks_the_default_profile_active_when_none_is_chosen() {
    let monica = Monica::start().await;
    monica.configure("[profiles.default]\nurl = \"https://my.monicahq.com\"\n");

    let output = monica
        .command()
        .args(["profiles", "list", "--json"])
        .output()
        .unwrap();

    let profiles: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(profiles.pointer("/0/active"), Some(&Value::from(true)));
}

#[tokio::test]
async fn it_lists_the_profiles_as_a_table() {
    let monica = Monica::start().await;
    monica.configure("active_profile = \"work\"\n\n[profiles.work]\nurl = \"https://monica.dundermifflin.com\"\n");

    let output = monica
        .command()
        .args(["profiles", "list"])
        .output()
        .unwrap();

    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with("Profile"));
    assert!(printed.contains("work     https://monica.dundermifflin.com"));
}

#[tokio::test]
async fn it_says_there_is_no_profile_yet() {
    let monica = Monica::start().await;

    monica
        .command()
        .args(["profiles", "list"])
        .assert()
        .success()
        .stdout("")
        .stderr(contains("monica auth login"));
}

#[tokio::test]
async fn it_exits_with_code_2_for_a_profile_name_that_is_not_accepted() {
    let monica = Monica::start().await;

    monica
        .command()
        .args(["profiles", "list", "--profile", "Michael Scott"])
        .assert()
        .code(2)
        .stdout("");
}

#[tokio::test]
async fn it_exits_with_code_1_when_the_configuration_cannot_be_read() {
    let monica = Monica::start().await;
    monica.configure("active_profile = [");

    monica
        .command()
        .args(["profiles", "list"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("config.toml"));
}
