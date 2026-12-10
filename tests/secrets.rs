// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The key reaches no stdout, no stderr and no file, whatever the command and however it ends.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{CANARY, EVERY_COMMAND, Monica};

fn assert_kept_secret(monica: &Monica, command: &str, output: &std::process::Output) {
    let canary = CANARY.as_bytes();
    let holds = |bytes: &[u8]| bytes.windows(canary.len()).any(|window| window == canary);

    assert!(
        !holds(&output.stdout),
        "{command} printed the key on stdout"
    );
    assert!(
        !holds(&output.stderr),
        "{command} printed the key on stderr"
    );
    for (file, content) in monica.configuration_files() {
        assert!(
            !holds(&content),
            "{command} wrote the key in {}",
            file.display()
        );
    }
}

async fn run_every_command_against(status: Option<u16>, extra: &[&str]) {
    let monica = Monica::start().await;
    match status {
        Some(status) => monica.fails_with(status).await,
        None => monica.serves_every_command().await,
    }

    for invocation in &EVERY_COMMAND {
        let output = monica.run(invocation, extra);

        assert_kept_secret(&monica, &invocation.args.join(" "), &output);
    }
}

#[tokio::test]
async fn no_command_reveals_the_key_in_a_table() {
    run_every_command_against(None, &["--verbose"]).await;
}

#[tokio::test]
async fn no_command_reveals_the_key_in_json() {
    run_every_command_against(None, &["--json", "--verbose"]).await;
}

#[tokio::test]
async fn no_command_reveals_the_key_when_it_is_refused() {
    run_every_command_against(Some(401), &["--verbose"]).await;
}

#[tokio::test]
async fn no_command_reveals_the_key_when_it_is_forbidden() {
    run_every_command_against(Some(403), &["--verbose"]).await;
}

#[tokio::test]
async fn no_command_reveals_the_key_when_nothing_is_found() {
    run_every_command_against(Some(404), &["--json", "--verbose"]).await;
}

#[tokio::test]
async fn no_command_reveals_the_key_when_monica_refuses_the_data() {
    run_every_command_against(Some(422), &["--json", "--verbose"]).await;
}

#[tokio::test]
async fn no_command_reveals_the_key_when_monica_fails() {
    run_every_command_against(Some(500), &["--verbose"]).await;
}

#[tokio::test]
async fn signing_in_with_a_refused_key_reveals_it_nowhere() {
    let monica = Monica::start().await;
    monica.fails_with(401).await;

    let output = monica
        .command()
        .args(["auth", "login", "--no-interaction", "--verbose"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(3));
    assert_kept_secret(&monica, "auth login", &output);
}
