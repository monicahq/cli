// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica life-events`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{Monica, assert_no_key};
use serde_json::{Value, json};

const EVENTS: &str = "vaults/dunder-mifflin/life-events";
const LUNCH: &str = "7c1e5a92-4b3d-4f80-a6e2-93d0b1c4f857";
const MEAL: &str = "b2f4d6a8-1c3e-4a5b-8d7f-0e9c2b4a6d81";
const BOARD_GAMES: &str = "8b2e5c70-1a94-4f38-b6d2-0e7c94a35f18";

fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[tokio::test]
async fn it_lists_the_life_event_types() {
    let monica = Monica::start().await;
    monica
        .answers("life-event-types", "life-event-types.json")
        .await;

    let output = monica
        .command()
        .args(["life-events", "types", "list"])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let line = printed
        .lines()
        .find(|line| line.contains("Board game night"))
        .unwrap();
    assert!(line.contains(BOARD_GAMES));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_lists_the_fields_of_a_life_event_type_one_line_each() {
    let monica = Monica::start().await;
    monica
        .answers(
            &format!("life-event-types/{MEAL}/fields"),
            "life-event-type-fields.json",
        )
        .await;

    let output = monica
        .command()
        .args(["life-events", "types", "fields", MEAL])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let venue = printed.lines().find(|line| line.contains("venue")).unwrap();
    for cell in ["Where", "88", "Venue", "text", "yes"] {
        assert!(venue.contains(cell), "{cell} is missing from {venue}");
    }
}

#[tokio::test]
async fn it_prints_the_fields_of_a_type_as_the_api_answered_with_json() {
    let monica = Monica::start().await;
    monica
        .answers(
            &format!("life-event-types/{MEAL}/fields"),
            "life-event-type-fields.json",
        )
        .await;

    let output = monica
        .command()
        .args(["life-events", "types", "fields", MEAL, "--json"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected: Value =
        serde_json::from_str(&common::fixture("life-event-type-fields.json")).unwrap();
    assert_eq!(printed, expected);
}

#[tokio::test]
async fn it_lists_the_life_events_a_contact_and_a_year_narrow() {
    let monica = Monica::start().await;
    monica.answers(EVENTS, "life-events.json").await;

    let output = monica
        .command()
        .args(["life-events", "list", "--vault", "dunder-mifflin"])
        .args(["--contact", "pam-beesly", "--type", MEAL, "--slice", "2026"])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_query().await,
        pairs(&[
            ("contact", "pam-beesly"),
            ("life_event_type", MEAL),
            ("slice", "2026"),
            ("page", "1"),
        ])
    );
    let printed = String::from_utf8_lossy(&output.stdout);
    let lunch = printed.lines().find(|line| line.contains(LUNCH)).unwrap();
    for cell in ["2026-10-09", "Meal", "Lunch at Cugino’s"] {
        assert!(lunch.contains(cell), "{cell} is missing from {lunch}");
    }
}

#[tokio::test]
async fn it_shows_a_life_event() {
    let monica = Monica::start().await;
    monica
        .answers(&format!("{EVENTS}/{LUNCH}"), "life-event.json")
        .await;

    let output = monica
        .command()
        .args(["life-events", "show", LUNCH, "--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    for value in [
        "Lunch at Cugino’s",
        "Meal",
        "2026-10-09",
        "Scranton",
        "Michael insisted on paying",
        "https://monica.test/vaults/dunder-mifflin/contacts/pam-beesly",
    ] {
        assert!(printed.contains(value), "{value} is missing from {printed}");
    }
}

#[tokio::test]
async fn it_records_a_life_event_with_the_names_of_the_specification() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", EVENTS, 201, Some("life-event-created.json"), 1)
        .await;

    let output = monica
        .command()
        .args(["life-events", "create", "--vault", "dunder-mifflin"])
        .args([
            "--type",
            MEAL,
            "--contact",
            "pam-beesly",
            "--contact",
            "jim-halpert",
        ])
        .args([
            "--date",
            "2026-12-01",
            "--description",
            "Had lunch together",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({
            "life_event_type": MEAL,
            "happened_on": "2026-12-01",
            "participants": ["pam-beesly", "jim-halpert"],
            "narrative": "Had lunch together",
        })
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains(LUNCH));
    assert!(String::from_utf8_lossy(&output.stderr).contains("The life event was recorded."));
}

#[tokio::test]
async fn it_records_a_life_event_from_a_document_with_its_fields() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", EVENTS, 201, Some("life-event-created.json"), 1)
        .await;
    let document = format!(
        "{{\"life_event_type\": \"{MEAL}\", \"happened_on\": \"2026-12-01\", \
         \"participants\": [\"pam-beesly\"], \"fields\": {{\"88\": \"Cugino’s\"}}}}"
    );

    let output = monica
        .command()
        .args([
            "life-events",
            "create",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .args(["--input", "-"])
        .write_stdin(document.clone())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(monica.received_body().await, document.into_bytes());
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(printed.pointer("/id"), Some(&json!(LUNCH)));
}

#[tokio::test]
async fn it_sends_only_what_changes_and_null_for_what_is_cleared() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{EVENTS}/{LUNCH}"),
            200,
            Some("life-event.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args(["life-events", "update", LUNCH, "--vault", "dunder-mifflin"])
        .args(["--title", "Lunch with Pam", "--clear-location"])
        .args(["--clear-duration-in-minutes", "--user-was-there", "false"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({
            "title": "Lunch with Pam",
            "location": null,
            "duration_in_minutes": null,
            "user_was_there": false,
        })
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("The life event was updated."));
}

#[tokio::test]
async fn it_clears_the_title_and_what_happened() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{EVENTS}/{LUNCH}"),
            200,
            Some("life-event.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args(["life-events", "update", LUNCH, "--vault", "dunder-mifflin"])
        .args(["--clear-title", "--clear-narrative"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(sent, json!({"title": null, "narrative": null}));
}

#[tokio::test]
async fn it_sends_nothing_when_an_update_names_no_field() {
    let monica = Monica::start().await;
    monica
        .accepts("PUT", &format!("{EVENTS}/{LUNCH}"), 200, None, 0)
        .await;

    let output = monica
        .command()
        .args(["life-events", "update", LUNCH, "--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[tokio::test]
async fn it_changes_the_type_date_and_participants_of_a_life_event() {
    let monica = Monica::start().await;
    monica
        .accepts(
            "PUT",
            &format!("{EVENTS}/{LUNCH}"),
            200,
            Some("life-event.json"),
            1,
        )
        .await;

    let output = monica
        .command()
        .args(["life-events", "update", LUNCH, "--vault", "dunder-mifflin"])
        .args(["--type", BOARD_GAMES, "--happened-on", "2026-12-02"])
        .args(["--contact", "dwight-schrute", "--duration-in-minutes", "90"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({
            "life_event_type": BOARD_GAMES,
            "happened_on": "2026-12-02",
            "participants": ["dwight-schrute"],
            "duration_in_minutes": 90,
        })
    );
}

#[tokio::test]
async fn it_exits_with_code_5_when_the_life_event_does_not_exist() {
    let monica = Monica::start().await;

    let output = monica
        .command()
        .args(["life-events", "show", LUNCH, "--vault", "dunder-mifflin"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(5));
}
