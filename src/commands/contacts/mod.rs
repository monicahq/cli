// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts list`, `search`, `show`, `create`, `update`, `pages` and `sections update`.

mod create;
mod list;
mod pages;
mod show;
mod update;
mod update_section;

use serde_json::Value;

use crate::api::Patch;
use crate::api::contacts::ContactName;
use crate::cli::{ClearNameOptions, ContactsCommand, Context, NameOptions, SectionsCommand};
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

/// What a contact shows, alone or after a change.
const RECORD: [Column; 6] = [
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_NICKNAME,
        pointer: "/attributes/nickname",
    },
    Column {
        label: messages::LABEL_TEMPLATE,
        pointer: "/attributes/template_name",
    },
    Column {
        label: messages::LABEL_FAVOURITE,
        pointer: "/attributes/is_favourite",
    },
    Column {
        label: messages::LABEL_LINK,
        pointer: "/links/web",
    },
];

/// Runs one `monica contacts` command.
pub(crate) fn run(
    command: ContactsCommand,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        ContactsCommand::List {
            filter,
            sort,
            paging,
        } => {
            let mut query = Vec::new();
            if let Some(filter) = &filter {
                query.push(("filter", filter.as_str()));
            }
            if let Some(sort) = &sort {
                query.push(("sort", sort.as_str()));
            }
            list::run(&query, paging.into(), context, output)
        }
        ContactsCommand::Search { query, paging } => {
            list::run(&[("query", &query)], paging.into(), context, output)
        }
        ContactsCommand::Show { id } => show::run(&id, context, output),
        ContactsCommand::Create(arguments) => create::run(arguments, context, output),
        ContactsCommand::Update(arguments) => update::run(arguments, context, output),
        ContactsCommand::Pages { id } => pages::run(&id, context, output),
        ContactsCommand::Sections(SectionsCommand::Update { id, section, input }) => {
            update_section::run(&id, &section, &input, context, output)
        }
    }
}

/// Prints the contact an answer holds, then the confirmation, if any.
fn print(output: &mut Output, body: Value, confirmation: Option<&str>) -> Result<(), Error> {
    let record = without_lone_data(body);
    if output.mode().json {
        return Ok(output.document(&record)?);
    }
    output.record(&record, &RECORD)?;
    output.flush()?;
    if let Some(confirmation) = confirmation {
        output.confirm(confirmation);
    }

    Ok(())
}

/// The name fields the flags give, and those they empty.
fn name(options: NameOptions, clear: &ClearNameOptions) -> ContactName {
    ContactName {
        prefix: Patch::from_options(options.prefix, clear.clear_prefix),
        first_name: Patch::from_options(options.first_name, clear.clear_first_name),
        middle_name: Patch::from_options(options.middle_name, clear.clear_middle_name),
        last_name: Patch::from_options(options.last_name, clear.clear_last_name),
        suffix: Patch::from_options(options.suffix, clear.clear_suffix),
        maiden_name: Patch::from_options(options.maiden_name, clear.clear_maiden_name),
        nickname: Patch::from_options(options.nickname, clear.clear_nickname),
        name_order: Patch::from_options(options.name_order, clear.clear_name_order),
    }
}
