// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica reminders create` and `update`: `/vaults/{vault}/contacts/{contact}/reminders`.

use crate::api::reminders::Reminder;
use crate::api::{self, ContactId, Patch, ReminderId};
use crate::cli::{self, Context, CreateReminder, ReminderOptions, UpdateReminder, input};
use crate::commands::{block_on, print_record, request_body};
use crate::error::Error;
use crate::output::{Column, Output, messages};

/// What a reminder shows after a change.
const RECORD: [Column; 9] = [
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_CONTACT,
        pointer: "/attributes/contact/name",
    },
    Column {
        label: messages::LABEL_STARTS_ON,
        pointer: "/attributes/starts_on",
    },
    Column {
        label: messages::LABEL_CADENCE,
        pointer: "/attributes/cadence",
    },
    Column {
        label: messages::LABEL_INTERVAL,
        pointer: "/attributes/interval",
    },
    Column {
        label: messages::LABEL_TIME,
        pointer: "/attributes/time",
    },
    Column {
        label: messages::LABEL_TIMEZONE,
        pointer: "/attributes/timezone",
    },
    Column {
        label: messages::LABEL_NEXT_DATE,
        pointer: "/attributes/next_date",
    },
];

/// Which fields an update empties.
#[derive(Default)]
struct Cleared {
    starts_on: bool,
    interval: bool,
    timezone: bool,
}

/// Sets a reminder on a contact, from the flags or the `--input` document.
pub(crate) fn create(
    arguments: CreateReminder,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = match &arguments.input {
        Some(source) => input::read(source)?,
        None => request_body(&reminder(arguments.reminder, &Cleared::default())),
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(arguments.contact);
    let created =
        block_on(async { Ok(api::reminders::create(&client, &vault, &contact, body).await?) })?;

    print_record(output, created, &RECORD, Some(messages::REMINDER_CREATED))
}

/// Changes what the flags or the document name, and keeps the rest.
pub(crate) fn update(
    arguments: UpdateReminder,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = if let Some(source) = &arguments.input {
        input::read(source)?
    } else {
        let cleared = Cleared {
            starts_on: arguments.clear_starts_on,
            interval: arguments.clear_interval,
            timezone: arguments.clear_timezone,
        };
        let change = reminder(arguments.reminder, &cleared);
        if change.is_empty() {
            return Err(cli::Error::NothingToChange.into());
        }
        request_body(&change)
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(arguments.contact);
    let reminder = ReminderId::new(arguments.id);
    let updated = block_on(async {
        Ok(api::reminders::update(&client, &vault, &contact, &reminder, body).await?)
    })?;

    print_record(output, updated, &RECORD, Some(messages::REMINDER_UPDATED))
}

fn reminder(options: ReminderOptions, cleared: &Cleared) -> Reminder {
    Reminder {
        name: options.name,
        starts_on: Patch::from_options(options.starts_on, cleared.starts_on),
        cadence: options.cadence,
        interval: Patch::from_options(options.interval, cleared.interval),
        time: options.time,
        timezone: Patch::from_options(options.timezone, cleared.timezone),
    }
}
