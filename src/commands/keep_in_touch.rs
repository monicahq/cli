// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica keep-in-touch list` and `snooze`.

use crate::api::keep_in_touch::Snooze;
use crate::api::{self, ContactId, Paging};
use crate::cli::{Context, KeepInTouchCommand};
use crate::commands::{block_on, list, print_record, request_body};
use crate::error::Error;
use crate::output::{Column, Output, messages};

const COLUMNS: [Column; 5] = [
    Column {
        label: messages::LABEL_CONTACT,
        pointer: "/contact/name",
    },
    Column {
        label: messages::LABEL_ID,
        pointer: "/contact/id",
    },
    Column {
        label: messages::LABEL_STATUS,
        pointer: "/attributes/status",
    },
    Column {
        label: messages::LABEL_NEXT_ON,
        pointer: "/attributes/effective_on",
    },
    Column {
        label: messages::LABEL_SNOOZED_UNTIL,
        pointer: "/attributes/snoozed_until",
    },
];

/// Runs one `monica keep-in-touch` command.
pub(crate) fn run(
    command: KeepInTouchCommand,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        KeepInTouchCommand::List { view, paging } => {
            list_rhythms(view.as_deref(), paging.into(), context, output)
        }
        KeepInTouchCommand::Snooze { contact, until } => snooze(&contact, until, context, output),
    }
}

/// `GET .../keep-in-touch`: the contacts with a rhythm, in the order and with the dates Monica gives.
fn list_rhythms(
    view: Option<&str>,
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let query: Vec<(&str, &str)> = view.map(|view| ("view", view)).into_iter().collect();

    block_on(list(output, paging, &COLUMNS, async |page, limit| {
        api::keep_in_touch::list(&client, &vault, &query, page, limit).await
    }))
}

/// `PUT .../contacts/{contact}/rhythm/snooze`.
fn snooze(
    contact: &str,
    until: String,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(contact);
    let body = request_body(&Snooze { until });
    let snoozed =
        block_on(async { Ok(api::keep_in_touch::snooze(&client, &vault, &contact, body).await?) })?;

    print_record(output, snoozed, &COLUMNS, Some(messages::CONTACT_SNOOZED))
}
