// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica reminders`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{Monica, assert_no_key};
use serde_json::{Value, json};

const REMINDERS: &str = "vaults/dunder-mifflin/reminders";
const PAM: &str = "vaults/dunder-mifflin/contacts/pam-beesly/reminders";
const ART_SCHOOL: &str = "4e7b2c90-3d15-4a86-9f21-8b0c6e5d7a13";

fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[tokio::test]
async fn it_lists_the_reminders_about_contacts() {
    let monica = Monica::start().await;
    monica.answers(REMINDERS, "reminders.json").await;

    let output = monica
        .command()
        .args([
            "reminders",
            "list",
            "--about",
            "contact",
            "--vault",
            "dunder-mifflin",
        ])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_query().await,
        pairs(&[("about", "contact"), ("page", "1")])
    );
    let printed = String::from_utf8_lossy(&output.stdout);
    let line = printed
        .lines()
        .find(|line| line.contains(ART_SCHOOL))
        .unwrap();
    for cell in [
        "Ask how the art school",
        "Pam Beesly",
        "monthly",
        "2026-10-14",
    ] {
        assert!(line.contains(cell), "{cell} is missing from {line}");
    }
    assert_no_key(&output);
}

#[tokio::test]
async fn it_lists_the_coming_dates_of_the_next_days() {
    let monica = Monica::start().await;
    monica
        .answers(
            "vaults/dunder-mifflin/reminder-occurrences",
            "reminder-occurrences.json",
        )
        .await;

    let output = monica
        .command()
        .args(["reminders", "list", "--upcoming", "--days", "30"])
        .args(["--vault", "dunder-mifflin"])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_query().await,
        pairs(&[("category", "upcoming"), ("days", "30"), ("page", "1")])
    );
    let printed = String::from_utf8_lossy(&output.stdout);
    let line = printed
        .lines()
        .find(|line| line.contains("2026-09-14"))
        .unwrap();
    for cell in ["Ask how the art school", "Pam Beesly", "overdue"] {
        assert!(line.contains(cell), "{cell} is missing from {line}");
    }
}

#[tokio::test]
async fn it_asks_monica_for_its_default_horizon_without_days() {
    let monica = Monica::start().await;
    monica
        .answers(
            "vaults/dunder-mifflin/reminder-occurrences",
            "reminder-occurrences.json",
        )
        .await;

    let output = monica
        .command()
        .args([
            "reminders",
            "list",
            "--upcoming",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_query().await,
        pairs(&[("category", "upcoming"), ("page", "1")])
    );
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        printed.pointer("/data/0/attributes/date"),
        Some(&json!("2026-09-14"))
    );
}

#[tokio::test]
async fn it_refuses_days_without_upcoming() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .args([
            "reminders",
            "list",
            "--days",
            "30",
            "--vault",
            "dunder-mifflin",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--upcoming"));
}

#[tokio::test]
async fn it_sets_a_reminder_on_a_contact() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", PAM, 201, Some("reminder.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "reminders",
            "create",
            "--contact",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--name", "Ask how the art school application went"])
        .args([
            "--starts-on",
            "2026-10-14",
            "--cadence",
            "monthly",
            "--interval",
            "1",
        ])
        .args(["--time", "09:00", "--timezone", "America/New_York"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({
            "name": "Ask how the art school application went",
            "starts_on": "2026-10-14",
            "cadence": "monthly",
            "interval": 1,
            "time": "09:00",
            "timezone": "America/New_York",
        })
    );
    let printed = String::from_utf8_lossy(&output.stdout);
    for value in [ART_SCHOOL, "Pam Beesly", "09:00", "America/New_York"] {
        assert!(printed.contains(value), "{value} is missing from {printed}");
    }
    assert!(String::from_utf8_lossy(&output.stderr).contains("The reminder was set."));
}

#[tokio::test]
async fn it_sets_a_reminder_from_a_document() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", PAM, 201, Some("reminder.json"), 1)
        .await;
    let document = "{\"name\": \"Ask about art school\", \"starts_on\": \"2026-10-14\", \
                    \"cadence\": \"once\", \"time\": \"09:00\"}";

    let output = monica
        .command()
        .args([
            "reminders",
            "create",
            "--contact",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--input", "-", "--json"])
        .write_stdin(document)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(monica.received_body().await, document.as_bytes());
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(printed.pointer("/id"), Some(&json!(ART_SCHOOL)));
}

#[tokio::test]
async fn it_changes_a_reminder_and_clears_its_timezone() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{PAM}/{ART_SCHOOL}"),
            200,
            Some("reminder.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args(["reminders", "update", ART_SCHOOL, "--contact", "pam-beesly"])
        .args([
            "--vault",
            "dunder-mifflin",
            "--time",
            "10:00",
            "--clear-timezone",
        ])
        .args(["--clear-interval", "--clear-starts-on"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({"starts_on": null, "interval": null, "time": "10:00", "timezone": null})
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("The reminder was updated."));
}

#[tokio::test]
async fn it_changes_the_name_and_cadence_of_a_reminder() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{PAM}/{ART_SCHOOL}"),
            200,
            Some("reminder.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args(["reminders", "update", ART_SCHOOL, "--contact", "pam-beesly"])
        .args([
            "--vault",
            "dunder-mifflin",
            "--name",
            "Call Pam",
            "--cadence",
            "yearly",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(sent, json!({"name": "Call Pam", "cadence": "yearly"}));
}

#[tokio::test]
async fn it_sends_nothing_when_a_reminder_update_names_no_field() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", &format!("{PAM}/{ART_SCHOOL}"), 200, None, 0)
        .await;

    let output = monica
        .command()
        .args(["reminders", "update", ART_SCHOOL, "--contact", "pam-beesly"])
        .args(["--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn it_exits_with_code_6_when_monica_refuses_the_reminder() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", PAM, 422, Some("validation-error.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "reminders",
            "create",
            "--contact",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .args(["--name", "Ask about art school", "--cadence", "fortnightly"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(6));
}
