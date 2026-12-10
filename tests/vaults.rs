// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica vaults`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use std::process::Stdio;

use common::{CANARY, Monica, assert_no_key};
use serde_json::{Value, json};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn it_lists_the_vaults_as_a_table() {
    let monica = Monica::start().await;
    monica.answers("vaults", "vaults.json").await;

    let output = monica.command().args(["vaults", "list"]).output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with("Id"));
    assert!(printed.contains("9d4f1c2e-7b3a-4f88-9a2d-6c1e5b0f7a31  Dunder Mifflin"));
    assert!(printed.contains("Schrute Farms"));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_lists_the_vaults_as_the_api_answered() {
    let monica = Monica::start().await;
    monica.answers("vaults", "vaults.json").await;

    let output = monica
        .command()
        .args(["vaults", "list", "--json"])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let fixture: Value =
        serde_json::from_str(&std::fs::read_to_string("tests/fixtures/vaults.json").unwrap())
            .unwrap();
    assert_eq!(printed, fixture);
}

#[tokio::test]
async fn it_reads_every_page_into_one_array() {
    let monica = Monica::start().await;
    for (page, name) in [("1", "Dunder Mifflin"), ("2", "Schrute Farms")] {
        Mock::given(method("GET"))
            .and(path("/api/v1/vaults"))
            .and(query_param("page", page))
            .and(query_param("per_page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{"type": "vault", "id": name, "attributes": {"name": name}}],
                "meta": {"page": page.parse::<u32>().unwrap(), "per_page": 1, "total": 2}
            })))
            .up_to_n_times(1)
            .expect(1)
            .mount(&monica.server)
            .await;
    }

    let output = monica
        .command()
        .args(["vaults", "list", "--all", "--limit", "1", "--json"])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        printed.pointer("/0/id"),
        Some(&Value::from("Dunder Mifflin"))
    );
    assert_eq!(
        printed.pointer("/1/id"),
        Some(&Value::from("Schrute Farms"))
    );
    assert_eq!(printed.as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn it_prints_an_empty_array_when_there_is_nothing_to_list() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({"data": [], "meta": {"page": 1, "per_page": 100, "total": 0}}),
            ),
        )
        .up_to_n_times(1)
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["vaults", "list", "--all", "--json"])
        .output()
        .unwrap();

    assert_eq!(String::from_utf8_lossy(&output.stdout), "[]\n");
}

#[tokio::test]
async fn it_shows_a_vault_without_the_data_wrapper() {
    let monica = Monica::start().await;
    monica.answers("vaults/dunder-mifflin", "vault.json").await;

    let output = monica
        .command()
        .args(["vaults", "show", "dunder-mifflin", "--json"])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        printed.get("id"),
        Some(&Value::from("9d4f1c2e-7b3a-4f88-9a2d-6c1e5b0f7a31"))
    );
    assert!(printed.get("data").is_none());
}

#[tokio::test]
async fn it_exits_with_code_5_when_the_vault_does_not_exist() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"message": "Not found."})))
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["vaults", "show", "sabre"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(5));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

#[tokio::test]
async fn it_stores_the_id_of_the_vault_chosen_by_its_slug() {
    let monica = Monica::start().await;
    monica.answers("vaults/dunder-mifflin", "vault.json").await;

    let output = monica
        .command()
        .args(["vaults", "use", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(
        monica
            .configuration()
            .contains("vault = \"9d4f1c2e-7b3a-4f88-9a2d-6c1e5b0f7a31\"")
    );
    assert!(!monica.configuration().contains(CANARY));
}

#[tokio::test]
async fn it_reaches_only_the_instance_of_the_profile_asked_for() {
    let monica = Monica::start().await;
    let other = MockServer::start().await;
    monica.answers("vaults", "vaults.json").await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&other)
        .await;
    monica.configure(&format!(
        "active_profile = \"home\"\n\n[profiles.home]\nurl = \"{}\"\n\n[profiles.work]\nurl = \"{}\"\n",
        other.uri(),
        monica.server.uri()
    ));

    let output = monica
        .command()
        .env_remove("MONICA_URL")
        .args(["vaults", "list", "--profile", "work"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
}

#[tokio::test]
async fn it_does_not_follow_a_redirect() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(301)
                .insert_header("location", "https://sabre.example/api/v1/vaults"),
        )
        .mount(&monica.server)
        .await;

    let output = monica.command().args(["vaults", "list"]).output().unwrap();

    assert_eq!(output.status.code(), Some(7));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("https://sabre.example/api/v1/vaults")
    );
    assert_no_key(&output);
}

#[tokio::test]
async fn it_writes_the_error_document_on_stderr_with_json() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).insert_header("x-request-id", "01JSCRANTON"))
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["vaults", "list", "--json"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(7));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error.pointer("/error/code"), Some(&Value::from(7)));
    assert!(
        error
            .pointer("/error/message")
            .and_then(Value::as_str)
            .unwrap()
            .contains("01JSCRANTON")
    );
}

#[tokio::test]
async fn it_neutralises_an_escape_sequence_in_a_vault_name() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"type": "vault", "id": "1", "attributes": {"name": "\u{1b}]0;Scranton\u{7}\u{202e}"}}],
            "meta": {"page": 1, "per_page": 25, "total": 1}
        })))
        .mount(&monica.server)
        .await;

    let output = monica.command().args(["vaults", "list"]).output().unwrap();

    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.contains("\\u{1B}]0;Scranton\\u{7}\\u{202E}"));
    assert!(!printed.contains('\u{1b}'));
}

#[tokio::test]
async fn it_ends_quietly_with_success_when_the_reader_closes_the_pipe() {
    let monica = Monica::start().await;
    monica.answers("vaults", "vaults.json").await;

    let mut child = monica
        .process()
        .args(["vaults", "list"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[tokio::test]
async fn it_shows_a_vault_one_value_per_line() {
    let monica = Monica::start().await;
    monica.answers("vaults/dunder-mifflin", "vault.json").await;

    let output = monica
        .command()
        .args(["vaults", "show", "dunder-mifflin"])
        .output()
        .unwrap();

    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with("Name         Dunder Mifflin\n"));
    assert!(printed.contains("Link         https://my.monicahq.com/vaults/dunder-mifflin"));
}

async fn two_pages(monica: &Monica) {
    for (page, name) in [("1", "Dunder Mifflin"), ("2", "Schrute Farms")] {
        Mock::given(method("GET"))
            .and(path("/api/v1/vaults"))
            .and(query_param("page", page))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{"type": "vault", "id": name, "attributes": {"name": name}}],
                "meta": {"page": page.parse::<u32>().unwrap(), "per_page": 1, "total": 2}
            })))
            .up_to_n_times(1)
            .mount(&monica.server)
            .await;
    }
}

#[tokio::test]
async fn it_prints_every_page_under_one_header() {
    let monica = Monica::start().await;
    two_pages(&monica).await;

    let output = monica
        .command()
        .args(["vaults", "list", "--all", "--limit", "1"])
        .output()
        .unwrap();

    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with("Id"));
    assert_eq!(printed.matches("Name").count(), 1);
    assert!(printed.contains("Dunder Mifflin"));
    assert!(printed.contains("Schrute Farms"));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[tokio::test]
async fn it_says_nothing_was_found_after_reading_every_page() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({"data": [], "meta": {"page": 1, "per_page": 100, "total": 0}}),
            ),
        )
        .up_to_n_times(1)
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["vaults", "list", "--all"])
        .output()
        .unwrap();

    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "Nothing found.\n");
}

#[tokio::test]
async fn it_confirms_the_choice_of_a_vault_unless_asked_not_to() {
    let monica = Monica::start().await;
    monica.answers("vaults/dunder-mifflin", "vault.json").await;

    let confirmed = monica
        .command()
        .args(["vaults", "use", "dunder-mifflin"])
        .output()
        .unwrap();
    let quiet = monica
        .command()
        .args(["vaults", "use", "dunder-mifflin", "--quiet"])
        .output()
        .unwrap();
    let json = monica
        .command()
        .args(["vaults", "use", "dunder-mifflin", "--json"])
        .output()
        .unwrap();

    assert!(String::from_utf8_lossy(&confirmed.stderr).contains("Dunder Mifflin"));
    assert_eq!(String::from_utf8_lossy(&quiet.stderr), "");
    assert_eq!(String::from_utf8_lossy(&json.stderr), "");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn it_exits_with_code_1_when_the_output_cannot_be_written() {
    let monica = Monica::start().await;
    monica.answers("vaults", "vaults.json").await;
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();

    let output = monica
        .process()
        .args(["vaults", "list"])
        .stdout(full)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
}
