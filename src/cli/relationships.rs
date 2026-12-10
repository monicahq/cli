// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica relationships`.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::PagingOptions;

/// List the relationship types, and link contacts to each other.
#[derive(Debug, Subcommand)]
pub(crate) enum RelationshipsCommand {
    /// List the relationship types of the account
    #[command(subcommand)]
    Types(RelationshipTypesCommand),
    /// List the relationships of a contact
    #[command(
        long_about = "List the relationships of a contact, current and ended.\n\n\
        Example:\n  monica relationships list pam-beesly"
    )]
    List {
        /// The id or the slug of the contact
        contact: String,
        /// The paging options.
        #[command(flatten)]
        paging: PagingOptions,
    },
    /// Link two contacts
    #[command(
        long_about = "Link a contact to another one with a relationship type of the account.\n\n\
        Read the types with monica relationships types list. --holds-role-a false gives the \
        contact the second role of the type, the child of a parent and child type.\n\n\
        Example:\n  monica relationships create --contact pam-beesly --related-contact \
        jim-halpert --type b52f0d7e-1c84-4a39-9e6b-3f7a20c5d816"
    )]
    Create(CreateRelationship),
    /// Delete a relationship
    #[command(
        long_about = "Delete a relationship of a contact. Without a terminal, --yes is required.\n\n\
        Example:\n  monica relationships delete 7c1e9a42-5b3d-4f60-a8e2-0d94b6c3f185 \
        --contact pam-beesly --yes"
    )]
    Delete {
        /// The id of the relationship
        id: String,
        /// The id or the slug of the contact it belongs to
        #[arg(long, value_name = "ID")]
        contact: String,
        /// Delete without asking
        #[arg(long)]
        yes: bool,
    },
}

/// `monica relationships types`.
#[derive(Debug, Subcommand)]
pub(crate) enum RelationshipTypesCommand {
    /// List the relationship types of the account
    #[command(
        long_about = "List the relationship types of the account, with their two roles.\n\n\
        Example:\n  monica relationships types list --all"
    )]
    List(PagingOptions),
}

/// `monica relationships create`.
#[derive(Debug, Args)]
pub(crate) struct CreateRelationship {
    /// The id or the slug of the contact
    #[arg(long, value_name = "ID")]
    pub(crate) contact: String,
    /// The id or the slug of the contact at the other end
    #[arg(long, value_name = "ID", required_unless_present = "input")]
    pub(crate) related_contact: Option<String>,
    /// The id of the relationship type
    #[arg(long = "type", value_name = "ID", required_unless_present = "input")]
    pub(crate) relationship_type: Option<String>,
    /// Whether the contact holds the first role of the type; true when absent
    #[arg(long, value_name = "BOOL")]
    pub(crate) holds_role_a: Option<bool>,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = ["related_contact", "relationship_type", "holds_role_a"]
    )]
    pub(crate) input: Option<PathBuf>,
}
