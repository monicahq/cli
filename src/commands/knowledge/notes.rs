// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica knowledge notes list`, `search` and `show`.

use serde_json::Value;

use crate::api::{self, FolderId, NoteId};
use crate::cli::Context;
use crate::commands::{block_on, print_records};
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

/// What a note shows in a list, or after a change.
pub(super) const COLUMNS: [Column; 3] = [
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_TITLE,
        pointer: "/attributes/title",
    },
    Column {
        label: messages::LABEL_FOLDER,
        pointer: "/attributes/folder/name",
    },
];

const FOUND: [Column; 3] = [
    Column {
        label: messages::LABEL_TYPE,
        pointer: "/type",
    },
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_TITLE,
        pointer: "/attributes/title",
    },
];

/// `GET .../knowledge/notes`: every note of the vault, or of one folder.
pub(crate) fn list(
    folder: Option<&str>,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let folder = folder.map(FolderId::new);
    let body =
        block_on(async { Ok(api::knowledge::notes(&client, &vault, folder.as_ref()).await?) })?;

    print_records(output, &body, &COLUMNS)
}

/// `GET .../knowledge/search`: the notes and lists matching the query, as Monica orders them.
pub(crate) fn search(query: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let body = block_on(async { Ok(api::knowledge::search(&client, &vault, query).await?) })?;

    print_records(output, &body, &FOUND)
}

/// `GET .../knowledge/notes/{note}`: the text of the note, or the whole note with `--json`.
pub(crate) fn show(id: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let note = NoteId::new(id);
    let note = without_lone_data(block_on(async {
        Ok(api::knowledge::note(&client, &vault, &note).await?)
    })?);

    if output.mode().json {
        return Ok(output.document(&note)?);
    }
    let text = note
        .pointer("/attributes/body")
        .and_then(Value::as_str)
        .unwrap_or_default();

    Ok(output.text(text)?)
}
