// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica profiles list` and `switch`.

mod list;
mod switch;

use crate::cli::{Context, ProfilesCommand};
use crate::error::Error;
use crate::output::Output;

/// Runs one `monica profiles` command.
pub(crate) fn run(
    command: ProfilesCommand,
    context: Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        ProfilesCommand::List => list::run(&context, output),
        ProfilesCommand::Switch { name } => switch::run(&name, context, output),
    }
}
