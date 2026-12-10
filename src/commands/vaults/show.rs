// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica vaults show`: `GET /vaults/{vault}`.

use crate::api::{self, VaultId};
use crate::cli::Context;
use crate::commands::block_on;
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

const COLUMNS: [Column; 6] = [
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_DESCRIPTION,
        pointer: "/attributes/description",
    },
    Column {
        label: messages::LABEL_CONTACTS,
        pointer: "/attributes/contact_count",
    },
    Column {
        label: messages::LABEL_DEFAULT,
        pointer: "/attributes/is_default",
    },
    Column {
        label: messages::LABEL_LINK,
        pointer: "/links/web",
    },
];

/// Shows one vault.
pub(crate) fn run(id: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let (_, client, _) = context.client()?;
    let vault = VaultId::new(id);
    let record = without_lone_data(block_on(async {
        Ok(api::vaults::show(&client, &vault).await?)
    })?);

    if output.mode().json {
        return Ok(output.document(&record)?);
    }

    Ok(output.record(&record, &COLUMNS)?)
}
