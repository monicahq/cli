// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica relationships`, driven through the binary.

#![expect(clippy::unwrap_used, reason = "test")]

mod common;

use common::{Monica, assert_no_key};
use serde_json::{Value, json};

const PAM: &str = "vaults/dunder-mifflin/contacts/pam-beesly/relationships";
const RELATIONSHIP: &str = "7c1e9a42-5b3d-4f60-a8e2-0d94b6c3f185";
const PARTNER: &str = "b52f0d7e-1c84-4a39-9e6b-3f7a20c5d816";

#[tokio::test]
async fn it_lists_the_relationship_types_with_their_roles() {
    let monica = Monica::start().await;
    monica
        .answers("relationship-types", "relationship-types.json")
        .await;

    let output = monica
        .command()
        .args(["relationships", "types", "list"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let godparent = printed
        .lines()
        .find(|line| line.contains("Godparent / Godchild"))
        .unwrap();
    assert!(godparent.contains("c60d8f14-9a27-4b53-8e01-2d7f5c3a6b48"));
    assert!(godparent.contains("Godchild"));
    assert_no_key(&output);
}

#[tokio::test]
async fn it_lists_the_relationships_of_a_contact() {
    let monica = Monica::start().await;
    monica.answers(PAM, "relationships.json").await;

    let output = monica
        .command()
        .args([
            "relationships",
            "list",
            "pam-beesly",
            "--vault",
            "dunder-mifflin",
        ])
        .env("COLUMNS", "200")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8_lossy(&output.stdout);
    let partner = printed
        .lines()
        .find(|line| line.contains(RELATIONSHIP))
        .unwrap();
    for cell in ["Partner", "Jim Halpert", "Pam Beesly", "current"] {
        assert!(partner.contains(cell), "{cell} is missing from {partner}");
    }
}

#[tokio::test]
async fn it_links_two_contacts() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", PAM, 201, Some("relationship.json"), 1)
        .await;

    let output = monica
        .command()
        .args(["relationships", "create", "--vault", "dunder-mifflin"])
        .args([
            "--contact",
            "pam-beesly",
            "--related-contact",
            "jim-halpert",
        ])
        .args(["--type", PARTNER, "--holds-role-a", "false"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let sent: Value = serde_json::from_slice(&monica.received_body().await).unwrap();
    assert_eq!(
        sent,
        json!({"relationship_type": PARTNER, "other_contact": "jim-halpert", "holds_role_a": false})
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains(RELATIONSHIP));
    assert!(String::from_utf8_lossy(&output.stderr).contains("The relationship was created."));
}

#[tokio::test]
async fn it_links_two_contacts_from_a_document_on_stdin() {
    let monica = Monica::start().await;
    monica
        .accepts("POST", PAM, 201, Some("relationship.json"), 1)
        .await;

    let output = monica
        .command()
        .args([
            "relationships",
            "create",
            "--vault",
            "dunder-mifflin",
            "--json",
        ])
        .args(["--contact", "pam-beesly", "--input", "-"])
        .write_stdin("{\"relationship_type\": \"b52f\", \"first_name\": \"Cece\"}")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        monica.received_body().await,
        b"{\"relationship_type\": \"b52f\", \"first_name\": \"Cece\"}"
    );
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(printed.pointer("/id"), Some(&json!(RELATIONSHIP)));
}

#[tokio::test]
async fn it_deletes_nothing_without_yes_when_it_cannot_ask() {
    let monica = Monica::start().await;
    monica
        .accepts("DELETE", &format!("{PAM}/{RELATIONSHIP}"), 204, None, 0)
        .await;

    let output = monica
        .command()
        .args([
            "relationships",
            "delete",
            RELATIONSHIP,
            "--contact",
            "pam-beesly",
        ])
        .args(["--vault", "dunder-mifflin", "--no-interaction"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--yes"));
}

#[tokio::test]
async fn it_deletes_a_relationship_with_yes() {
    let monica = Monica::start().await;
    monica
        .accepts("DELETE", &format!("{PAM}/{RELATIONSHIP}"), 204, None, 1)
        .await;

    let output = monica
        .command()
        .args([
            "relationships",
            "delete",
            RELATIONSHIP,
            "--contact",
            "pam-beesly",
        ])
        .args(["--vault", "dunder-mifflin", "--yes"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains(&format!("The relationship {RELATIONSHIP} was deleted."))
    );
}
