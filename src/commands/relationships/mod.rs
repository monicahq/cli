// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica relationships types list`, `list`, `create` and `delete`.

mod create;
mod delete;
mod list;
mod types;

use crate::cli::{Context, RelationshipTypesCommand, RelationshipsCommand};
use crate::error::Error;
use crate::output::{Column, Output, messages};

/// What a relationship shows, in a list or alone.
const COLUMNS: [Column; 5] = [
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_TYPE,
        pointer: "/attributes/relationship_type/name",
    },
    Column {
        label: messages::LABEL_CONTACT_A,
        pointer: "/attributes/contact_a/name",
    },
    Column {
        label: messages::LABEL_CONTACT_B,
        pointer: "/attributes/contact_b/name",
    },
    Column {
        label: messages::LABEL_STATUS,
        pointer: "/attributes/status",
    },
];

/// Runs one `monica relationships` command.
pub(crate) fn run(
    command: RelationshipsCommand,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        RelationshipsCommand::Types(RelationshipTypesCommand::List(paging)) => {
            types::run(paging.into(), context, output)
        }
        RelationshipsCommand::List { contact, paging } => {
            list::run(&contact, paging.into(), context, output)
        }
        RelationshipsCommand::Create(arguments) => create::run(arguments, context, output),
        RelationshipsCommand::Delete { id, contact, yes } => {
            delete::run(&id, &contact, yes, context, output)
        }
    }
}
