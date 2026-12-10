// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica reminders list`: `GET /vaults/{vault}/reminders`, or the coming dates with `--upcoming`.

use crate::api::{self, Paging};
use crate::cli::Context;
use crate::commands::{block_on, list};
use crate::error::Error;
use crate::output::{Column, Output, messages};

const REMINDER: [Column; 5] = [
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_CONTACT,
        pointer: "/attributes/contact/name",
    },
    Column {
        label: messages::LABEL_CADENCE,
        pointer: "/attributes/cadence",
    },
    Column {
        label: messages::LABEL_NEXT_DATE,
        pointer: "/attributes/next_date",
    },
];

const OCCURRENCE: [Column; 4] = [
    Column {
        label: messages::LABEL_DATE,
        pointer: "/attributes/date",
    },
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_SUBJECT,
        pointer: "/attributes/subject/name",
    },
    Column {
        label: messages::LABEL_CATEGORY,
        pointer: "/attributes/category",
    },
];

/// The reminders of the vault, about one kind of record when `about` says which.
pub(crate) fn reminders(
    about: Option<&str>,
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let query: Vec<(&str, &str)> = about.map(|about| ("about", about)).into_iter().collect();

    block_on(list(output, paging, &REMINDER, async |page, limit| {
        api::reminders::list(&client, &vault, &query, page, limit).await
    }))
}

/// The coming dates of the vault's reminders, as far ahead as `days` says, or Monica's default.
pub(crate) fn upcoming(
    days: Option<u32>,
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let days = days.map(|days| days.to_string());
    let mut query = vec![("category", "upcoming")];
    if let Some(days) = &days {
        query.push(("days", days.as_str()));
    }

    block_on(list(output, paging, &OCCURRENCE, async |page, limit| {
        api::reminders::occurrences(&client, &vault, &query, page, limit).await
    }))
}
