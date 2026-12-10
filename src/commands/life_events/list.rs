// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica life-events list`: `GET /vaults/{vault}/life-events`.

use crate::api::{self, Paging};
use crate::cli::Context;
use crate::commands::{block_on, list};
use crate::error::Error;
use crate::output::{Column, Output, messages};

const COLUMNS: [Column; 4] = [
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_DATE,
        pointer: "/attributes/happened_on",
    },
    Column {
        label: messages::LABEL_TYPE,
        pointer: "/attributes/life_event_type/name",
    },
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
];

/// Lists the life events the query narrows, page by page.
pub(crate) fn run(
    query: &[(&str, &str)],
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;

    block_on(list(output, paging, &COLUMNS, async |page, limit| {
        api::life_events::list(&client, &vault, query, page, limit).await
    }))
}
