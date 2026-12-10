// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica knowledge folders list|create` and `monica knowledge notes list|search|show|create|update`.

mod folders;
mod notes;
mod write_note;

use crate::cli::{Context, FoldersCommand, KnowledgeCommand, NotesCommand};
use crate::error::Error;
use crate::output::Output;

/// Runs one `monica knowledge` command.
pub(crate) fn run(
    command: KnowledgeCommand,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        KnowledgeCommand::Folders(FoldersCommand::List) => folders::list(context, output),
        KnowledgeCommand::Folders(FoldersCommand::Create { name }) => {
            folders::create(name, context, output)
        }
        KnowledgeCommand::Notes(NotesCommand::List { folder }) => {
            notes::list(folder.as_deref(), context, output)
        }
        KnowledgeCommand::Notes(NotesCommand::Search { query }) => {
            notes::search(&query, context, output)
        }
        KnowledgeCommand::Notes(NotesCommand::Show { id }) => notes::show(&id, context, output),
        KnowledgeCommand::Notes(NotesCommand::Create(note)) => {
            write_note::create(note, context, output)
        }
        KnowledgeCommand::Notes(NotesCommand::Update { id, note }) => {
            write_note::update(&id, note, context, output)
        }
    }
}
