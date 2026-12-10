// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica reminders`.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::PagingOptions;

/// List reminders and their coming dates, and set reminders on contacts.
#[derive(Debug, Subcommand)]
pub(crate) enum RemindersCommand {
    /// List the reminders of the vault, or their coming dates
    #[command(
        long_about = "List the reminders of the vault. With --upcoming, list the dates that come \
        next instead, as Monica computes them.\n\n\
        Example:\n  monica reminders list --upcoming --days 30"
    )]
    List {
        /// Only the reminders about a contact, an entity or a group
        #[arg(long, value_name = "KIND", conflicts_with = "upcoming")]
        about: Option<String>,
        /// List the coming dates instead of the reminders
        #[arg(long)]
        upcoming: bool,
        /// How many days ahead the coming dates go
        #[arg(long, requires = "upcoming", value_parser = clap::value_parser!(u32).range(1..))]
        days: Option<u32>,
        /// The paging options.
        #[command(flatten)]
        paging: PagingOptions,
    },
    /// Set a reminder on a contact
    #[command(
        long_about = "Set a reminder on a contact. --cadence takes once, weekly, monthly or \
        yearly.\n\n\
        Example:\n  monica reminders create --contact pam-beesly --name \"Ask about art school\" \
        --starts-on 2026-12-14 --cadence once --time 09:00"
    )]
    Create(CreateReminder),
    /// Change a reminder of a contact
    #[command(
        long_about = "Change a reminder of a contact. What you do not name is kept; \
        --clear-<field> empties a field.\n\n\
        Example:\n  monica reminders update 4e7b2c90-3d15-4a86-9f21-8b0c6e5d7a13 \
        --contact pam-beesly --time 10:00"
    )]
    Update(UpdateReminder),
}

/// The fields of a reminder, one flag per field of the API.
#[derive(Debug, Args)]
pub(crate) struct ReminderOptions {
    /// What to be reminded of
    #[arg(long)]
    pub(crate) name: Option<String>,
    /// The first day, as YYYY-MM-DD
    #[arg(long, value_name = "DATE")]
    pub(crate) starts_on: Option<String>,
    /// once, weekly, monthly or yearly
    #[arg(long)]
    pub(crate) cadence: Option<String>,
    /// Every how many weeks, months or years
    #[arg(long)]
    pub(crate) interval: Option<u32>,
    /// The time of day, as HH:MM
    #[arg(long)]
    pub(crate) time: Option<String>,
    /// The timezone, by its IANA name
    #[arg(long)]
    pub(crate) timezone: Option<String>,
}

/// `monica reminders create`.
#[derive(Debug, Args)]
pub(crate) struct CreateReminder {
    /// The id or the slug of the contact
    #[arg(long, value_name = "ID")]
    pub(crate) contact: String,
    /// The fields of the reminder.
    #[command(flatten)]
    pub(crate) reminder: ReminderOptions,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = ["name", "starts_on", "cadence", "interval", "time", "timezone"]
    )]
    pub(crate) input: Option<PathBuf>,
}

/// `monica reminders update`.
#[derive(Debug, Args)]
pub(crate) struct UpdateReminder {
    /// The id of the reminder
    pub(crate) id: String,
    /// The id or the slug of the contact it belongs to
    #[arg(long, value_name = "ID")]
    pub(crate) contact: String,
    /// The fields to give a value.
    #[command(flatten)]
    pub(crate) reminder: ReminderOptions,
    /// Empty the first day
    #[arg(long, conflicts_with = "starts_on")]
    pub(crate) clear_starts_on: bool,
    /// Empty the interval
    #[arg(long, conflicts_with = "interval")]
    pub(crate) clear_interval: bool,
    /// Go back to the account's timezone
    #[arg(long, conflicts_with = "timezone")]
    pub(crate) clear_timezone: bool,
    /// The JSON document to send instead of the flags, from a file, or from stdin with -
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = [
            "name",
            "starts_on",
            "cadence",
            "interval",
            "time",
            "timezone",
            "clear_starts_on",
            "clear_interval",
            "clear_timezone",
        ]
    )]
    pub(crate) input: Option<PathBuf>,
}
