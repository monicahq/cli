// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica keep-in-touch`.

use clap::Subcommand;

use super::PagingOptions;

/// See whom Monica says to reach out to, and snooze a contact.
#[derive(Debug, Subcommand)]
pub(crate) enum KeepInTouchCommand {
    /// List the contacts to keep in touch with
    #[command(
        long_about = "List the contacts with a keep in touch rhythm, in the order and with the \
        dates Monica computes. --view takes needs_attention, upcoming or all.\n\n\
        Example:\n  monica keep-in-touch list --view needs_attention"
    )]
    List {
        /// Which contacts to show
        #[arg(long, value_name = "VIEW")]
        view: Option<String>,
        /// The paging options.
        #[command(flatten)]
        paging: PagingOptions,
    },
    /// Snooze the keep in touch rhythm of a contact
    #[command(
        long_about = "Snooze the keep in touch rhythm of a contact until a day.\n\n\
        Example:\n  monica keep-in-touch snooze jim-halpert --until 2026-12-14"
    )]
    Snooze {
        /// The id or the slug of the contact
        contact: String,
        /// The day the rhythm starts again, as YYYY-MM-DD
        #[arg(long, value_name = "DATE")]
        until: String,
    },
}
