// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every command as an agent or a script runs it: no terminal, `--no-interaction --json`.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{EVERY_COMMAND, EVERY_PAGED_LIST, Monica};
use serde_json::{Value, json};

#[tokio::test]
async fn every_command_prints_one_json_document_or_nothing_without_a_terminal() {
    let monica = Monica::start().await;
    monica.serves_every_command().await;

    for invocation in &EVERY_COMMAND {
        let output = monica.run(invocation, &["--no-interaction", "--json"]);

        let command = invocation.args.join(" ");
        assert_eq!(output.status.code(), Some(0), "{command}: {output:?}");
        if invocation.prints {
            let printed: Result<Value, _> = serde_json::from_slice(&output.stdout);
            assert!(printed.is_ok(), "{command} printed no JSON document");
        } else {
            assert!(output.stdout.is_empty(), "{command} printed on stdout");
        }
    }
}

#[tokio::test]
async fn every_paged_list_prints_an_empty_array_for_an_empty_collection() {
    let monica = Monica::start().await;
    wiremock::Mock::given(wiremock::matchers::any())
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_raw(common::fixture("empty-page.json"), "application/json"),
        )
        .mount(&monica.server)
        .await;

    for args in EVERY_PAGED_LIST {
        let one_page = monica
            .command()
            .args(args)
            .args(["--vault", "dunder-mifflin", "--no-interaction", "--json"])
            .output()
            .unwrap();
        let every_page = monica
            .command()
            .args(args)
            .args([
                "--vault",
                "dunder-mifflin",
                "--no-interaction",
                "--json",
                "--all",
            ])
            .output()
            .unwrap();

        let command = args.join(" ");
        let printed: Value = serde_json::from_slice(&one_page.stdout).unwrap();
        assert_eq!(printed.get("data"), Some(&json!([])), "{command}");
        let printed: Value = serde_json::from_slice(&every_page.stdout).unwrap();
        assert_eq!(printed, json!([]), "{command} --all");
    }
}

#[tokio::test]
async fn a_deletion_that_would_ask_fails_at_once_and_names_yes() {
    let monica = Monica::start().await;
    monica.serves_every_command().await;

    let output = monica
        .command()
        .args([
            "relationships",
            "delete",
            "7c1e9a42-5b3d-4f60-a8e2-0d94b6c3f185",
        ])
        .args(["--contact", "pam-beesly", "--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("--yes"));
}

#[tokio::test]
async fn signing_in_without_a_key_fails_at_once_and_names_the_variable() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .env_remove("MONICA_API_KEY")
        .args(["auth", "login", "--no-interaction"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("MONICA_API_KEY"));
}
