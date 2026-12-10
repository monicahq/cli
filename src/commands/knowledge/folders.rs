// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica knowledge folders list` and `create`: `/vaults/{vault}/knowledge/folders`.

use crate::api::{self, knowledge::NewFolder};
use crate::cli::Context;
use crate::commands::{block_on, print_records, request_body};
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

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
        label: messages::LABEL_NOTES,
        pointer: "/attributes/note_count",
    },
    Column {
        label: messages::LABEL_LISTS,
        pointer: "/attributes/list_count",
    },
];

/// Lists every folder of the vault.
pub(crate) fn list(context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let body = block_on(async { Ok(api::knowledge::folders(&client, &vault).await?) })?;

    print_records(output, &body, &COLUMNS)
}

/// Creates a folder.
pub(crate) fn create(name: String, context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let body = request_body(&NewFolder { name });
    let created = without_lone_data(block_on(async {
        Ok(api::knowledge::create_folder(&client, &vault, body).await?)
    })?);

    if output.mode().json {
        return Ok(output.document(&created)?);
    }
    output.record(&created, &COLUMNS)?;
    output.flush()?;
    output.confirm(messages::FOLDER_CREATED);

    Ok(())
}
