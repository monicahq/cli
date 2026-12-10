// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica vaults list`: `GET /vaults`.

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
        label: messages::LABEL_CONTACTS,
        pointer: "/attributes/contact_count",
    },
    Column {
        label: messages::LABEL_DEFAULT,
        pointer: "/attributes/is_default",
    },
];

/// Lists the vaults of the account, page by page.
pub(crate) fn run(paging: Paging, context: &Context, output: &mut Output) -> Result<(), Error> {
    let (_, client, _) = context.client()?;

    block_on(list(output, paging, &COLUMNS, async |page, limit| {
        api::vaults::list(&client, page, limit).await
    }))
}
