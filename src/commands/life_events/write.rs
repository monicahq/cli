// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica life-events create` and `update`.

use crate::api::life_events::LifeEventFields;
use crate::api::{self, ContactId, LifeEventId, LifeEventTypeId, Patch};
use crate::cli::{self, Context, CreateLifeEvent, LifeEventOptions, UpdateLifeEvent, input};
use crate::commands::{block_on, print_record, request_body};
use crate::error::Error;
use crate::output::{Output, messages};

/// Which fields an update empties.
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per command line flag"
)]
#[derive(Default)]
struct Cleared {
    title: bool,
    narrative: bool,
    location: bool,
    duration_in_minutes: bool,
}

/// `POST .../life-events`, from the flags or the `--input` document.
pub(crate) fn create(
    arguments: CreateLifeEvent,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = match &arguments.input {
        Some(source) => input::read(source)?,
        None => request_body(&event(arguments.event, &Cleared::default())),
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let created = block_on(async { Ok(api::life_events::create(&client, &vault, body).await?) })?;

    print_record(
        output,
        created,
        &super::RECORD,
        Some(messages::LIFE_EVENT_CREATED),
    )
}

/// `PUT .../life-events/{id}`: changes what the flags or the document name, keeps the rest.
pub(crate) fn update(
    arguments: UpdateLifeEvent,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = if let Some(source) = &arguments.input {
        input::read(source)?
    } else {
        let cleared = Cleared {
            title: arguments.clear_title,
            narrative: arguments.clear_narrative,
            location: arguments.clear_location,
            duration_in_minutes: arguments.clear_duration_in_minutes,
        };
        let change = event(arguments.event, &cleared);
        if change.is_empty() {
            return Err(cli::Error::NothingToChange.into());
        }
        request_body(&change)
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let event = LifeEventId::new(arguments.id);
    let updated =
        block_on(async { Ok(api::life_events::update(&client, &vault, &event, body).await?) })?;

    print_record(
        output,
        updated,
        &super::RECORD,
        Some(messages::LIFE_EVENT_UPDATED),
    )
}

fn event(options: LifeEventOptions, cleared: &Cleared) -> LifeEventFields {
    let participants = (!options.participants.is_empty()).then(|| {
        options
            .participants
            .into_iter()
            .map(ContactId::new)
            .collect()
    });

    LifeEventFields {
        life_event_type: options.life_event_type.map(LifeEventTypeId::new),
        happened_on: options.happened_on,
        participants,
        title: Patch::from_options(options.title, cleared.title),
        narrative: Patch::from_options(options.narrative, cleared.narrative),
        location: Patch::from_options(options.location, cleared.location),
        duration_in_minutes: Patch::from_options(
            options.duration_in_minutes,
            cleared.duration_in_minutes,
        ),
        user_was_there: options.user_was_there,
    }
}
