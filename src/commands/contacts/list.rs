// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts list` and `search`: `GET /vaults/{vault}/contacts`.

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
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_NICKNAME,
        pointer: "/attributes/nickname",
    },
    Column {
        label: messages::LABEL_FAVOURITE,
        pointer: "/attributes/is_favourite",
    },
];

/// Lists the contacts of the vault the query narrows, page by page.
pub(crate) fn run(
    query: &[(&str, &str)],
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;

    block_on(list(output, paging, &COLUMNS, async |page, limit| {
        api::contacts::list(&client, &vault, query, page, limit).await
    }))
}
