// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Opt in checks against a real Monica, run by hand, never in CI:
//!
//! ```sh
//! MONICA_LIVE_URL=https://monica.example MONICA_API_KEY=... MONICA_LIVE_VAULT=<id> \
//!     cargo test --test live -- --ignored --test-threads 1
//! ```
//!
//! The vault must be one kept for tests: the CLI deletes neither contacts nor notes, so each run
//! leaves a contact and a note behind. Nothing is written to the system keychain.

#![expect(clippy::unwrap_used, reason = "test")]
#![expect(
    clippy::expect_used,
    reason = "test: names the variable that is missing"
)]

use std::process::{Command, Output};

use serde_json::Value;

const MARKDOWN: &str = "# Dundies\n\n| Award | Winner |\n| --- | --- |\n| Best dressed | Pam |  \n\nÉté à Scranton 🏆\n";

fn variable(name: &str) -> String {
    std::env::var(name).expect(name)
}

fn monica(directory: &tempfile::TempDir, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_monica"));
    command
        .env_remove("MONICA_PROFILE")
        .env("MONICA_URL", variable("MONICA_LIVE_URL"))
        .env("MONICA_API_KEY", variable("MONICA_API_KEY"))
        .env("MONICA_VAULT", variable("MONICA_LIVE_VAULT"))
        .env("MONICA_CONFIG_DIR", directory.path())
        .args(args)
        .args(["--no-interaction", "--json"]);

    command
}

fn succeeds(output: &Output) -> Value {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let key = variable("MONICA_API_KEY");
    assert!(!String::from_utf8_lossy(&output.stdout).contains(&key));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(&key));

    serde_json::from_slice(&output.stdout).unwrap()
}

fn text(record: &Value, pointer: &str) -> String {
    record
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap()
        .to_owned()
}

#[test]
#[ignore = "reaches a real Monica; run by hand with MONICA_LIVE_URL"]
fn it_signs_in_through_the_environment() {
    let directory = tempfile::tempdir().unwrap();

    let status = succeeds(&monica(&directory, &["auth", "status"]).output().unwrap());

    assert!(status.is_object());
    assert!(
        std::fs::read_dir(directory.path())
            .unwrap()
            .next()
            .is_none()
    );
}

#[test]
#[ignore = "reaches a real Monica; run by hand with MONICA_LIVE_URL"]
fn it_creates_reads_and_renames_a_contact() {
    let directory = tempfile::tempdir().unwrap();
    let args = [
        "contacts",
        "create",
        "--first-name",
        "Creed",
        "--last-name",
        "Bratton",
    ];

    let created = succeeds(&monica(&directory, &args).output().unwrap());
    let id = text(&created, "/id");
    let renamed = succeeds(
        &monica(
            &directory,
            &["contacts", "update", &id, "--nickname", "William"],
        )
        .output()
        .unwrap(),
    );
    let shown = succeeds(
        &monica(&directory, &["contacts", "show", &id])
            .output()
            .unwrap(),
    );

    assert_eq!(text(&renamed, "/attributes/nickname"), "William");
    assert_eq!(text(&shown, "/attributes/first_name"), "Creed");
    assert_eq!(text(&shown, "/attributes/nickname"), "William");
    let found = succeeds(
        &monica(&directory, &["contacts", "search", "Bratton"])
            .output()
            .unwrap(),
    );
    let ids: Vec<String> = found
        .get("data")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|contact| text(contact, "/id"))
        .collect();
    assert!(ids.contains(&id));
}

#[test]
#[ignore = "reaches a real Monica; run by hand with MONICA_LIVE_URL"]
fn it_writes_and_reads_back_a_note_byte_for_byte() {
    let directory = tempfile::tempdir().unwrap();
    let mut create = monica(
        &directory,
        &[
            "knowledge",
            "notes",
            "create",
            "--title",
            "Dundies",
            "--stdin",
        ],
    );
    create
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());

    let mut child = create.spawn().unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), MARKDOWN.as_bytes()).unwrap();
    let created = succeeds(&child.wait_with_output().unwrap());
    let id = text(&created, "/id");
    succeeds(
        &monica(
            &directory,
            &[
                "knowledge",
                "notes",
                "update",
                &id,
                "--title",
                "Dundies 2026",
            ],
        )
        .output()
        .unwrap(),
    );
    let shown = succeeds(
        &monica(&directory, &["knowledge", "notes", "show", &id])
            .output()
            .unwrap(),
    );

    assert_eq!(text(&shown, "/attributes/title"), "Dundies 2026");
    assert_eq!(text(&shown, "/attributes/body"), MARKDOWN);
}
