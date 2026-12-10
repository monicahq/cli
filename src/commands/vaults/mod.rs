// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica vaults list`, `show` and `use`.

mod list;
mod show;
mod use_vault;

use crate::cli::{Context, VaultsCommand};
use crate::error::Error;
use crate::output::Output;

/// Runs one `monica vaults` command.
pub(crate) fn run(
    command: VaultsCommand,
    context: Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        VaultsCommand::List(paging) => list::run(paging.into(), &context, output),
        VaultsCommand::Show { id } => show::run(&id, &context, output),
        VaultsCommand::Use { id } => use_vault::run(&id, context, output),
    }
}
