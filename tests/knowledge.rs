// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica knowledge`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use std::io::Write;

use common::{Monica, assert_no_key, fixture};
use serde_json::{Value, json};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

const FOLDERS: &str = "vaults/dunder-mifflin/knowledge/folders";
const NOTES: &str = "vaults/dunder-mifflin/knowledge/notes";
const NOTE: &str = "7a2d9e4f-1c63-4b85-9f07-3e6c8a1d5b92";
const OFFICE: &str = "2b7e4c91-0d5a-4f38-9c16-8e3a7f1b5d24";

/// Front matter, a table, text outside ASCII, trailing spaces and no final line break.
const SPEECH: &str = "---\ntitle: Dundies\nyear: 2026\n---\n\n| Award | Winner |\n| --- | --- |\n| Best dressed | Pam |  \n\nÉté à Scranton, naïveté, 🏆  \n\n    indented code\t\n  ";

fn file(content: &[u8]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(content).unwrap();

    file
}

fn note_holding(text: &str) -> String {
    let mut note: Value = serde_json::from_str(&fixture("knowledge-note.json")).unwrap();
    *note.pointer_mut("/data/attributes/body").unwrap() = json!(text);

    note.to_string()
}

#[tokio::test]
async fn it_sends_the_text_of_a_note_byte_for_byte() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", NOTES, 201, Some("knowledge-note.json"), 1)
        .await;
    let speech = file(SPEECH.as_bytes());

    let output = monica
        .command()
        .args(["knowledge", "notes", "create", "--vault", "dunder-mifflin"])
        .args(["--title", "Dundies speech", "--folder", OFFICE])
        .args(["--file", speech.path().to_str().unwrap()])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({"title": "Dundies speech", "body": SPEECH, "folder_id": OFFICE})
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("The note was created."));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_prints_the_text_of_a_note_byte_for_byte() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/api/v1/{NOTES}/{NOTE}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(note_holding(SPEECH), "application/json"),
        )
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "show",
            NOTE,
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), SPEECH);
}

#[tokio::test]
async fn it_sends_the_text_read_from_stdin_to_update_a_note() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{NOTES}/{NOTE}"),
            200,
            Some("knowledge-note.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "update",
            NOTE,
            "--vault",
            "dunder-mifflin",
            "--stdin",
        ])
        .write_stdin(SPEECH)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(sent, json!({"body": SPEECH}));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Dundies speech"));
}

#[tokio::test]
async fn it_changes_only_the_title_it_is_given() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{NOTES}/{NOTE}"),
            200,
            Some("knowledge-note.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "update",
            NOTE,
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--title", "Dundies 2026", "--json"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(sent, json!({"title": "Dundies 2026"}));
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(printed.pointer("/id"), Some(&json!(NOTE)));
}

#[tokio::test]
async fn it_sends_nothing_when_an_update_names_no_field() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", &format!("{NOTES}/{NOTE}"), 200, None, 0)
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "update",
            NOTE,
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn it_refuses_a_file_and_stdin_together() {
    let monica = Monica::start().await;
    let speech = file(SPEECH.as_bytes());

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "create",
            "--vault",
            "dunder-mifflin",
            "--stdin",
        ])
        .args(["--file", speech.path().to_str().unwrap()])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn it_sends_nothing_when_the_text_is_not_utf_8() {
    let monica = Monica::start().await;
    monica.accepts("POST", NOTES, 201, None, 0).await;
    let speech = file(b"Scranton \xff");

    let output = monica
        .command()
        .args(["knowledge", "notes", "create", "--vault", "dunder-mifflin"])
        .args(["--file", speech.path().to_str().unwrap()])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not UTF-8 text"));
}

#[tokio::test]
async fn it_prints_the_whole_note_with_json() {
    let monica = Monica::start().await;
    monica
        .answers(&format!("{NOTES}/{NOTE}"), "knowledge-note.json")
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "show",
            NOTE,
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let answered: Value = serde_json::from_str(&fixture("knowledge-note.json")).unwrap();
    assert_eq!(Some(&printed), answered.get("data"));
}

#[tokio::test]
async fn it_exits_with_5_for_a_note_it_cannot_reach() {
    let monica = Monica::start().await;
    monica
        .accepts("GET", &format!("{NOTES}/{NOTE}"), 404, None, 1)
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "show",
            NOTE,
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(5));
}

#[tokio::test]
async fn it_lists_the_notes_of_one_folder() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/api/v1/{NOTES}")))
        .and(query_param("folder", OFFICE))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("knowledge-notes.json"), "application/json"),
        )
        .expect(1)
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "list",
            "--folder",
            OFFICE,
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let speech = printed
        .lines()
        .find(|line| line.contains("Dundies speech"))
        .unwrap();
    assert!(speech.contains(NOTE));
    assert!(speech.contains("Office"));
    assert!(printed.contains("Fire drill"));
}

#[tokio::test]
async fn it_searches_the_notes_and_the_lists() {
    let monica = Monica::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/vaults/dunder-mifflin/knowledge/search"))
        .and(query_param("query", "Dundies"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("knowledge-search.json"), "application/json"),
        )
        .expect(1)
        .mount(&monica.server)
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "notes",
            "search",
            "Dundies",
            "--vault",
            "dunder-mifflin",
        ])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.contains("knowledge_note"));
    assert!(printed.contains("knowledge_list"));
}

#[tokio::test]
async fn it_lists_the_folders_in_one_request_without_paging() {
    let monica = Monica::start().await;
    monica.answers(FOLDERS, "knowledge-folders.json").await;

    let output = monica
        .command()
        .args(["knowledge", "folders", "list", "--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.starts_with("Id"));
    assert!(printed.contains("Warehouse"));
    let requests = monica.server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests.first().map(|request| request.url.query()),
        Some(None)
    );
}

#[tokio::test]
async fn it_prints_the_folders_as_the_api_answered() {
    let monica = Monica::start().await;
    monica.answers(FOLDERS, "knowledge-folders.json").await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "folders",
            "list",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let answered: Value = serde_json::from_str(&fixture("knowledge-folders.json")).unwrap();
    assert_eq!(printed, answered);
}

#[tokio::test]
async fn it_creates_a_folder() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", FOLDERS, 201, Some("knowledge-folder.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "knowledge",
            "folders",
            "create",
            "--name",
            "Warehouse",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(sent, json!({"name": "Warehouse"}));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Warehouse"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("The folder was created."));
}
