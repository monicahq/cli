// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use std::io::Write;

use common::{Monica, assert_no_key, fixture};
use serde_json::{Value, json};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

const CONTACTS: &str = "vaults/dunder-mifflin/contacts";
const PAM: &str = "vaults/dunder-mifflin/contacts/pam-beesly";

fn sent(body: &[u8]) -> Value {
    serde_json::from_slice(body).unwrap()
}

fn document(file: &tempfile::NamedTempFile) -> &str {
    file.path().to_str().unwrap()
}

fn input(content: &str) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(content.as_bytes()).unwrap();

    file
}

#[tokio::test]
async fn it_lists_the_contacts_of_the_vault_as_a_table() {
    let monica = Monica::start().await;
    monica.answers(CONTACTS, "contacts.json").await;

    let output = monica
        .command()
        .args(["contacts", "list", "--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with("Id"));
    assert!(printed.contains("Pam Beesly"));
    assert!(printed.contains("Dwight Kurt Schrute"));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_sends_the_filter_and_the_sort_as_given() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/api/v1/{CONTACTS}")))
        .and(query_param("filter", "favourites"))
        .and(query_param("sort", "last_name"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(fixture("contacts.json"), "application/json"),
        )
        .expect(1)
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args(["contacts", "list", "--vault", "dunder-mifflin"])
        .args(["--filter", "favourites", "--sort", "last_name"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
}

#[tokio::test]
async fn it_returns_every_match_of_a_search_with_its_id() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/api/v1/{CONTACTS}")))
        .and(query_param("query", "Scranton"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(fixture("contacts.json"), "application/json"),
        )
        .expect(1)
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "search",
            "Scranton",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        printed.pointer("/data/0/id"),
        Some(&json!("c4a1f7b2-8e36-4d59-b0a7-2f5c9d81e364"))
    );
    assert_eq!(
        printed.pointer("/data/1/id"),
        Some(&json!("7b2e9034-5c18-4af6-9d21-0e83b6c47a5f"))
    );
}

#[tokio::test]
async fn it_shows_one_contact() {
    let monica = Monica::start().await;
    monica.answers(PAM, "contact.json").await;

    let output = monica
        .command()
        .args([
            "contacts",
            "show",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.contains("Pam Beesly"));
    assert!(printed.contains("Pammy"));
    assert!(printed.contains("Default contact"));
}

#[tokio::test]
async fn it_shows_the_contact_as_the_api_answered_without_the_data_wrapper() {
    let monica = Monica::start().await;
    monica.answers(PAM, "contact.json").await;

    let output = monica
        .command()
        .args([
            "contacts",
            "show",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let answered: Value = serde_json::from_str(&fixture("contact.json")).unwrap();
    assert_eq!(Some(&printed), answered.get("data"));
}

#[tokio::test]
async fn it_exits_with_5_for_a_contact_it_cannot_reach() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "GET",
            "vaults/dunder-mifflin/contacts/jan-levinson",
            404,
            None,
            1,
        )
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "show",
            "jan-levinson",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(5));
}

#[tokio::test]
async fn it_exits_with_2_when_no_vault_is_chosen() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .args(["contacts", "list"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("monica vaults use"));
}

#[tokio::test]
async fn it_creates_a_contact_from_the_flags() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", CONTACTS, 201, Some("contact.json"), 1)
        .await;

    let output = monica
        .command()
        .args(["contacts", "create", "--vault", "dunder-mifflin"])
        .args([
            "--first-name",
            "Pam",
            "--last-name",
            "Beesly",
            "--template-version",
            "4",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        sent(&monica.received_body().await),
        json!({"first_name": "Pam", "last_name": "Beesly", "structure_version_id": 4})
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Pam Beesly"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("The contact was created."));
}

#[tokio::test]
async fn it_creates_a_contact_from_a_document() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", CONTACTS, 201, Some("contact.json"), 1)
        .await;
    let file = input("{\"first_name\": \"Pam\", \"is_favourite\": true}");

    let output = monica
        .command()
        .args([
            "contacts",
            "create",
            "--vault",
            "dunder-mifflin",
            "--input",
            document(&file),
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_body().await,
        b"{\"first_name\": \"Pam\", \"is_favourite\": true}"
    );
}

#[tokio::test]
async fn it_exits_with_6_and_names_the_fields_monica_refused() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", CONTACTS, 422, Some("validation-error.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "create",
            "--vault",
            "dunder-mifflin",
            "--nickname",
            "Pammy",
            "--json",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(6));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error.pointer("/error/code"), Some(&json!(6)));
    assert_eq!(
        error.pointer("/error/fields/first_name/0"),
        Some(&json!("The first name field is required."))
    );
}

#[tokio::test]
async fn it_clears_the_fields_asked_and_leaves_out_the_others() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", &format!("{PAM}/name"), 200, Some("contact.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "update",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--last-name", "Halpert", "--clear-nickname"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        sent(&monica.received_body().await),
        json!({"last_name": "Halpert", "nickname": null})
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("The contact was updated."));
}

#[tokio::test]
async fn it_sends_an_update_document_from_stdin_byte_for_byte() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", &format!("{PAM}/name"), 200, Some("contact.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "update",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
            "--input",
            "-",
        ])
        .write_stdin("{\"nickname\": null}\n")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(monica.received_body().await, b"{\"nickname\": null}\n");
}

#[tokio::test]
async fn it_sends_nothing_when_an_update_names_no_field() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", &format!("{PAM}/name"), 200, None, 0)
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "update",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn it_refuses_a_flag_beside_a_document() {
    let monica = Monica::start().await;
    let file = input("{}");

    let output = monica
        .command()
        .args([
            "contacts",
            "update",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--clear-nickname", "--input", document(&file)])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn it_sends_nothing_when_the_document_is_not_a_json_object() {
    let monica = Monica::start().await;
    monica.accepts("POST", CONTACTS, 201, None, 0).await;
    let file = input("first_name: Pam");

    let output = monica
        .command()
        .args([
            "contacts",
            "create",
            "--vault",
            "dunder-mifflin",
            "--input",
            document(&file),
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not a JSON object"));
}

#[tokio::test]
async fn it_lists_every_field_of_a_contact_with_its_section() {
    let monica = Monica::start().await;
    monica
        .answers(&format!("{PAM}/pages"), "contact-pages.json")
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "pages",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let nickname = printed
        .lines()
        .find(|line| line.contains("Nickname"))
        .unwrap();
    for cell in ["Contact", "31", "Ways to reach", "118", "Pammy"] {
        assert!(nickname.contains(cell), "{cell} is missing from {nickname}");
    }
}

#[tokio::test]
async fn it_prints_the_pages_as_the_api_answered() {
    let monica = Monica::start().await;
    monica
        .answers(&format!("{PAM}/pages"), "contact-pages.json")
        .await;

    let output = monica
        .command()
        .args([
            "contacts",
            "pages",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let answered: Value = serde_json::from_str(&fixture("contact-pages.json")).unwrap();
    assert_eq!(Some(&printed), answered.get("data"));
}

#[tokio::test]
async fn it_writes_a_section_from_a_document() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{PAM}/sections/31"),
            200,
            Some("contact.json"),
            1,
        )
        .await;
    let file = input("{\"fields\": {\"118\": \"Pammy\"}}");

    let output = monica
        .command()
        .args([
            "contacts",
            "sections",
            "update",
            "pam-beesly",
            "31",
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--input", document(&file)])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_body().await,
        b"{\"fields\": {\"118\": \"Pammy\"}}"
    );
}
