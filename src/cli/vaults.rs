// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica vaults`.

use clap::Subcommand;

use super::PagingOptions;

/// List the vaults and choose the default one.
#[derive(Debug, Subcommand)]
pub(crate) enum VaultsCommand {
    /// List the vaults of the account
    #[command(long_about = "List the vaults of the account.\n\n\
        Example:\n  monica vaults list --all --json")]
    List(PagingOptions),
    /// Show one vault
    #[command(long_about = "Show one vault, by its id or its slug.\n\n\
        Example:\n  monica vaults show dunder-mifflin")]
    Show {
        /// The id or the slug of the vault
        id: String,
    },
    /// Make a vault the default of the profile; nothing changes in Monica
    #[command(
        long_about = "Make a vault the default of the profile, after checking it exists.\n\n\
        Nothing changes in Monica: the choice is kept in the configuration of this computer.\n\n\
        Example:\n  monica vaults use dunder-mifflin"
    )]
    Use {
        /// The id or the slug of the vault
        id: String,
    },
}
