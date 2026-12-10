// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica keep-in-touch`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{Monica, assert_no_key};
use serde_json::{Value, json};

const KEEP_IN_TOUCH: &str = "vaults/dunder-mifflin/keep-in-touch";
const SNOOZE: &str = "vaults/dunder-mifflin/contacts/jim-halpert/rhythm/snooze";

#[tokio::test]
async fn it_lists_the_contacts_that_need_attention_in_monicas_order() {
    let monica = Monica::start().await;
    monica.answers(KEEP_IN_TOUCH, "keep-in-touch.json").await;

    let output = monica
        .command()
        .args(["keep-in-touch", "list", "--view", "needs_attention"])
        .args(["--vault", "dunder-mifflin"])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let query: Vec<(String, String)> = monica.received_query().await;
    assert_eq!(
        query.first(),
        Some(&("view".to_owned(), "needs_attention".to_owned()))
    );
    let printed = String::from_utf8_lossy(&output.stdout);
    let kevin = printed.find("Kevin Malone").unwrap();
    let jim = printed.find("Jim Halpert").unwrap();
    assert!(kevin < jim);
    let line = printed
        .lines()
        .find(|line| line.contains("Kevin Malone"))
        .unwrap();
    for cell in [
        "b81e4d27-0c5a-4f93-8e16-7a3d92c5f0e4",
        "overdue",
        "2026-10-01",
    ] {
        assert!(line.contains(cell), "{cell} is missing from {line}");
    }
    assert_no_key(&output);
}

#[tokio::test]
async fn it_prints_the_list_as_the_api_answered_with_json() {
    let monica = Monica::start().await;
    monica.answers(KEEP_IN_TOUCH, "keep-in-touch.json").await;

    let output = monica
        .command()
        .args([
            "keep-in-touch",
            "list",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        printed.pointer("/data/1/contact/name"),
        Some(&json!("Jim Halpert"))
    );
}

#[tokio::test]
async fn it_snoozes_a_contact_until_a_day() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", SNOOZE, 200, Some("rhythm-snoozed.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "keep-in-touch",
            "snooze",
            "jim-halpert",
            "--until",
            "2026-12-14",
        ])
        .args(["--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(sent, json!({"until": "2026-12-14"}));
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.contains("snoozed"));
    assert!(printed.contains("2026-12-14"));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("The keep in touch rhythm was snoozed.")
    );
}

#[tokio::test]
async fn it_requires_the_day_a_snooze_ends() {
    let monica = Monica::start().await;
    monica.accepts("PUT", SNOOZE, 200, None, 0).await;

    let output = monica
        .command()
        .args([
            "keep-in-touch",
            "snooze",
            "jim-halpert",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--until"));
}
