// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica life-events`.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::PagingOptions;

/// Record what happened with contacts, with the account's life event types.
#[derive(Debug, Subcommand)]
pub(crate) enum LifeEventsCommand {
    /// List the life event types and the fields they ask for
    #[command(subcommand)]
    Types(LifeEventTypesCommand),
    /// List the life events of the vault
    #[command(
        long_about = "List the life events of the vault, newest first, as Monica orders them.\n\n\
        --slice takes upcoming, past or a year.\n\n\
        Example:\n  monica life-events list --contact pam-beesly --slice 2026"
    )]
    List {
        /// Only the life events of this contact
        #[arg(long, value_name = "ID")]
        contact: Option<String>,
        /// Only the life events of this type
        #[arg(long = "type", value_name = "ID")]
        life_event_type: Option<String>,
        /// Only upcoming, past, or one year's life events
        #[arg(long, value_name = "SLICE")]
        slice: Option<String>,
        /// The paging options.
        #[command(flatten)]
        paging: PagingOptions,
    },
    /// Show one life event
    #[command(long_about = "Show one life event.\n\n\
        Example:\n  monica life-events show 7c1e5a92-4b3d-4f80-a6e2-93d0b1c4f857")]
    Show {
        /// The id of the life event
        id: String,
    },
    /// Record a life event
    #[command(
        long_about = "Record a life event. --contact is repeated for each participant; the first \
        is the contact the event is about. The values of the type's own fields go in a JSON \
        document with --input: read them with monica life-events types fields.\n\n\
        Example:\n  monica life-events create --type b2f4d6a8-1c3e-4a5b-8d7f-0e9c2b4a6d81 \
        --contact pam-beesly --date 2026-12-01 --description \"Had lunch together\""
    )]
    Create(CreateLifeEvent),
    /// Change a life event
    #[command(
        long_about = "Change a life event. What you do not name is kept; --clear-<field> empties \
        a field. With --input, a key set to null empties the field.\n\n\
        Example:\n  monica life-events update 7c1e5a92-4b3d-4f80-a6e2-93d0b1c4f857 --clear-location"
    )]
    Update(UpdateLifeEvent),
}

/// `monica life-events types`.
#[derive(Debug, Subcommand)]
pub(crate) enum LifeEventTypesCommand {
    /// List the life event types of the account
    #[command(long_about = "List the life event types of the account.\n\n\
        Example:\n  monica life-events types list --all")]
    List(PagingOptions),
    /// List the fields a life event type asks for
    #[command(
        long_about = "List the sections and fields a life event type asks for, with the ids a \
        life event's fields document takes.\n\n\
        Example:\n  monica life-events types fields b2f4d6a8-1c3e-4a5b-8d7f-0e9c2b4a6d81 --json"
    )]
    Fields {
        /// The id of the life event type
        id: String,
    },
}

/// The fields of a life event, one flag per field of the API.
#[derive(Debug, Args)]
pub(crate) struct LifeEventOptions {
    /// The id of the life event type
    #[arg(long = "type", value_name = "ID")]
    pub(crate) life_event_type: Option<String>,
    /// The day it happened, as YYYY-MM-DD
    #[arg(long, visible_alias = "date", value_name = "DATE")]
    pub(crate) happened_on: Option<String>,
    /// A participant, by id or slug; repeat for each, the first being the subject
    #[arg(long = "contact", value_name = "ID")]
    pub(crate) participants: Vec<String>,
    /// The title
    #[arg(long)]
    pub(crate) title: Option<String>,
    /// What happened
    #[arg(long, visible_alias = "description")]
    pub(crate) narrative: Option<String>,
    /// Where it happened
    #[arg(long)]
    pub(crate) location: Option<String>,
    /// How long it lasted, in minutes
    #[arg(long, value_name = "MINUTES")]
    pub(crate) duration_in_minutes: Option<u32>,
    /// Whether you were there
    #[arg(long, value_name = "BOOL")]
    pub(crate) user_was_there: Option<bool>,
}

/// `monica life-events create`.
#[derive(Debug, Args)]
pub(crate) struct CreateLifeEvent {
    /// The fields of the life event.
    #[command(flatten)]
    pub(crate) event: LifeEventOptions,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = [
            "life_event_type",
            "happened_on",
            "participants",
            "title",
            "narrative",
            "location",
            "duration_in_minutes",
            "user_was_there",
        ]
    )]
    pub(crate) input: Option<PathBuf>,
}

/// `monica life-events update`.
#[derive(Debug, Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per command line flag"
)]
pub(crate) struct UpdateLifeEvent {
    /// The id of the life event
    pub(crate) id: String,
    /// The fields to give a value.
    #[command(flatten)]
    pub(crate) event: LifeEventOptions,
    /// Empty the title
    #[arg(long, conflicts_with = "title")]
    pub(crate) clear_title: bool,
    /// Empty what happened
    #[arg(long, conflicts_with = "narrative")]
    pub(crate) clear_narrative: bool,
    /// Empty the location
    #[arg(long, conflicts_with = "location")]
    pub(crate) clear_location: bool,
    /// Empty the duration
    #[arg(long, conflicts_with = "duration_in_minutes")]
    pub(crate) clear_duration_in_minutes: bool,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = [
            "life_event_type",
            "happened_on",
            "participants",
            "title",
            "narrative",
            "location",
            "duration_in_minutes",
            "user_was_there",
            "clear_title",
            "clear_narrative",
            "clear_location",
            "clear_duration_in_minutes",
        ]
    )]
    pub(crate) input: Option<PathBuf>,
}
