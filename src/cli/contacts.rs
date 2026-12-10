// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts`.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::PagingOptions;

/// List, search, read, create and update the contacts of a vault.
#[derive(Debug, Subcommand)]
pub(crate) enum ContactsCommand {
    /// List the contacts of the vault
    #[command(
        long_about = "List the contacts of the vault, in the order of the people screen.\n\n\
        --filter and --sort take the values Monica accepts for that screen.\n\n\
        Example:\n  monica contacts list --sort last_name --all --json"
    )]
    List {
        /// Show only one group of contacts, such as favourites
        #[arg(long, value_name = "GROUP")]
        filter: Option<String>,
        /// Order the contacts by this key
        #[arg(long, value_name = "KEY")]
        sort: Option<String>,
        /// The paging options.
        #[command(flatten)]
        paging: PagingOptions,
    },
    /// Search the contacts of the vault by name
    #[command(
        long_about = "Search the contacts of the vault. Every match is printed with its id, so \
        you can choose between people who share a name.\n\n\
        Example:\n  monica contacts search \"Dwight\" --json"
    )]
    Search {
        /// What to look for
        query: String,
        /// The paging options.
        #[command(flatten)]
        paging: PagingOptions,
    },
    /// Show one contact
    #[command(long_about = "Show one contact, by its id or its slug.\n\n\
        Example:\n  monica contacts show pam-beesly")]
    Show {
        /// The id or the slug of the contact
        id: String,
    },
    /// Create a contact
    #[command(
        long_about = "Create a contact from its name, or from a JSON document with --input.\n\n\
        The contact follows the vault's default template unless --template-version names \
        another. Fill its sections afterwards with monica contacts sections update.\n\n\
        Example:\n  monica contacts create --first-name Dwight --last-name Schrute"
    )]
    Create(CreateContact),
    /// Change the name of a contact
    #[command(
        long_about = "Change the name of a contact. A field you do not name is kept; \
        --clear-<field> empties it. With --input, a key set to null empties the field.\n\n\
        Example:\n  monica contacts update pam-beesly --last-name Halpert --clear-nickname"
    )]
    Update(UpdateContact),
    /// List the pages, sections and fields of a contact
    #[command(
        long_about = "List the pages, sections and fields of a contact's template, with their ids \
        and what the contact holds. The ids are the ones monica contacts sections update takes.\n\n\
        Example:\n  monica contacts pages pam-beesly --json"
    )]
    Pages {
        /// The id or the slug of the contact
        id: String,
    },
    /// Write the values of a contact's sections
    #[command(subcommand)]
    Sections(SectionsCommand),
}

/// Write the values of a contact's sections.
#[derive(Debug, Subcommand)]
pub(crate) enum SectionsCommand {
    /// Write the values of one section from a JSON document
    #[command(
        long_about = "Write the values of one section of a contact, from a JSON document shaped \
        as Monica's API reference describes it. Read the section and field ids with monica \
        contacts pages.\n\n\
        Example:\n  monica contacts sections update pam-beesly 31 --input ways-to-reach.json"
    )]
    Update {
        /// The id or the slug of the contact
        id: String,
        /// The id of the section
        section: String,
        /// The JSON document to send, from a file, or from stdin with -
        #[arg(long, value_name = "FILE")]
        input: PathBuf,
    },
}

/// The name fields of a contact, one flag per field of the API.
#[derive(Debug, Args)]
pub(crate) struct NameOptions {
    /// The prefix, such as Dr
    #[arg(long)]
    pub(crate) prefix: Option<String>,
    /// The first name
    #[arg(long)]
    pub(crate) first_name: Option<String>,
    /// The middle name
    #[arg(long)]
    pub(crate) middle_name: Option<String>,
    /// The last name
    #[arg(long)]
    pub(crate) last_name: Option<String>,
    /// The suffix, such as Jr
    #[arg(long)]
    pub(crate) suffix: Option<String>,
    /// The maiden name
    #[arg(long)]
    pub(crate) maiden_name: Option<String>,
    /// The nickname
    #[arg(long)]
    pub(crate) nickname: Option<String>,
    /// The order the name is written in, as Monica names it
    #[arg(long, value_name = "ORDER")]
    pub(crate) name_order: Option<String>,
}

/// `monica contacts create`.
#[derive(Debug, Args)]
pub(crate) struct CreateContact {
    /// The name of the contact.
    #[command(flatten)]
    pub(crate) name: NameOptions,
    /// The id of the template version the contact follows; the vault's default when absent
    #[arg(long, value_name = "ID")]
    pub(crate) template_version: Option<u64>,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = [
            "prefix",
            "first_name",
            "middle_name",
            "last_name",
            "suffix",
            "maiden_name",
            "nickname",
            "name_order",
            "template_version",
        ]
    )]
    pub(crate) input: Option<PathBuf>,
}

/// `monica contacts update`.
#[derive(Debug, Args)]
pub(crate) struct UpdateContact {
    /// The id or the slug of the contact
    pub(crate) id: String,
    /// The fields to give a value.
    #[command(flatten)]
    pub(crate) name: NameOptions,
    /// The fields to empty.
    #[command(flatten)]
    pub(crate) clear: ClearNameOptions,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = [
            "prefix",
            "first_name",
            "middle_name",
            "last_name",
            "suffix",
            "maiden_name",
            "nickname",
            "name_order",
            "clear_prefix",
            "clear_first_name",
            "clear_middle_name",
            "clear_last_name",
            "clear_suffix",
            "clear_maiden_name",
            "clear_nickname",
            "clear_name_order",
        ]
    )]
    pub(crate) input: Option<PathBuf>,
}

/// The name fields to empty, one flag per field.
#[derive(Debug, Default, Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per command line flag"
)]
pub(crate) struct ClearNameOptions {
    /// Empty the prefix
    #[arg(long, conflicts_with = "prefix")]
    pub(crate) clear_prefix: bool,
    /// Empty the first name
    #[arg(long, conflicts_with = "first_name")]
    pub(crate) clear_first_name: bool,
    /// Empty the middle name
    #[arg(long, conflicts_with = "middle_name")]
    pub(crate) clear_middle_name: bool,
    /// Empty the last name
    #[arg(long, conflicts_with = "last_name")]
    pub(crate) clear_last_name: bool,
    /// Empty the suffix
    #[arg(long, conflicts_with = "suffix")]
    pub(crate) clear_suffix: bool,
    /// Empty the maiden name
    #[arg(long, conflicts_with = "maiden_name")]
    pub(crate) clear_maiden_name: bool,
    /// Empty the nickname
    #[arg(long, conflicts_with = "nickname")]
    pub(crate) clear_nickname: bool,
    /// Go back to the account's name order
    #[arg(long, conflicts_with = "name_order")]
    pub(crate) clear_name_order: bool,
}
