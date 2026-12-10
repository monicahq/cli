// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica profiles`.

use clap::Subcommand;

/// List the profiles and choose the active one.
#[derive(Debug, Subcommand)]
pub(crate) enum ProfilesCommand {
    /// List the profiles of this computer
    #[command(
        long_about = "List the profiles of this computer, their instance and their default vault.\n\n\
        Example:\n  monica profiles list"
    )]
    List,
    /// Make a profile the active one
    #[command(
        long_about = "Make a profile the one used when --profile and MONICA_PROFILE are absent.\n\n\
        Example:\n  monica profiles switch work"
    )]
    Switch {
        /// The name of the profile
        name: String,
    },
}
