// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica reminders list`, `create` and `update`.

mod list;
mod write;

use crate::cli::{Context, RemindersCommand};
use crate::error::Error;
use crate::output::Output;

/// Runs one `monica reminders` command.
pub(crate) fn run(
    command: RemindersCommand,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        RemindersCommand::List {
            about,
            upcoming,
            days,
            paging,
        } => {
            if upcoming {
                return list::upcoming(days, paging.into(), context, output);
            }
            list::reminders(about.as_deref(), paging.into(), context, output)
        }
        RemindersCommand::Create(arguments) => write::create(arguments, context, output),
        RemindersCommand::Update(arguments) => write::update(arguments, context, output),
    }
}
