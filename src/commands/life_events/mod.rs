// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica life-events types list|fields`, `list`, `show`, `create` and `update`.

mod list;
mod types;
mod write;

use crate::api::{self, LifeEventId};
use crate::cli::{Context, LifeEventTypesCommand, LifeEventsCommand};
use crate::commands::{block_on, print_record};
use crate::error::Error;
use crate::output::{Column, Output, messages};

/// What a life event shows, alone or after a change.
const RECORD: [Column; 7] = [
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_TYPE,
        pointer: "/attributes/life_event_type/name",
    },
    Column {
        label: messages::LABEL_DATE,
        pointer: "/attributes/happened_on",
    },
    Column {
        label: messages::LABEL_LOCATION,
        pointer: "/attributes/location",
    },
    Column {
        label: messages::LABEL_NARRATIVE,
        pointer: "/attributes/narrative",
    },
    Column {
        label: messages::LABEL_LINK,
        pointer: "/links/web",
    },
];

/// Runs one `monica life-events` command.
pub(crate) fn run(
    command: LifeEventsCommand,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        LifeEventsCommand::Types(LifeEventTypesCommand::List(paging)) => {
            types::list_types(paging.into(), context, output)
        }
        LifeEventsCommand::Types(LifeEventTypesCommand::Fields { id }) => {
            types::fields(&id, context, output)
        }
        LifeEventsCommand::List {
            contact,
            life_event_type,
            slice,
            paging,
        } => {
            let mut query = Vec::new();
            if let Some(contact) = &contact {
                query.push(("contact", contact.as_str()));
            }
            if let Some(kind) = &life_event_type {
                query.push(("life_event_type", kind.as_str()));
            }
            if let Some(slice) = &slice {
                query.push(("slice", slice.as_str()));
            }
            list::run(&query, paging.into(), context, output)
        }
        LifeEventsCommand::Show { id } => show(&id, context, output),
        LifeEventsCommand::Create(arguments) => write::create(arguments, context, output),
        LifeEventsCommand::Update(arguments) => write::update(arguments, context, output),
    }
}

/// `GET .../life-events/{id}`.
fn show(id: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let event = LifeEventId::new(id);
    let body = block_on(async { Ok(api::life_events::show(&client, &vault, &event).await?) })?;

    print_record(output, body, &RECORD, None)
}
