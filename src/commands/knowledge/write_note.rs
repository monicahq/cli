// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica knowledge notes create` and `update`.

use std::path::Path;

use serde_json::Value;

use crate::api::{self, FolderId, NoteId, knowledge::Note};
use crate::cli::{self, Context, NoteOptions, input};
use crate::commands::{block_on, request_body};
use crate::error::Error;
use crate::output::{Output, messages, without_lone_data};

/// `POST .../knowledge/notes`.
pub(crate) fn create(
    options: NoteOptions,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = request_body(&note(options)?);
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let created =
        block_on(async { Ok(api::knowledge::create_note(&client, &vault, body).await?) })?;

    print(output, created, messages::NOTE_CREATED)
}

/// `PUT .../knowledge/notes/{note}`: changes what the flags name and keeps the rest.
pub(crate) fn update(
    id: &str,
    options: NoteOptions,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let change = note(options)?;
    if change.is_empty() {
        return Err(cli::Error::NothingToChange.into());
    }
    let body = request_body(&change);
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let note = NoteId::new(id);
    let updated =
        block_on(async { Ok(api::knowledge::update_note(&client, &vault, &note, body).await?) })?;

    print(output, updated, messages::NOTE_UPDATED)
}

/// The fields the flags give, the text read from the file or from stdin.
fn note(options: NoteOptions) -> Result<Note, Error> {
    let body = match (&options.file, options.stdin) {
        (Some(file), _) => Some(input::text(file)?),
        (None, true) => Some(input::text(Path::new("-"))?),
        (None, false) => None,
    };

    Ok(Note {
        title: options.title,
        body,
        folder_id: options.folder.map(FolderId::new),
    })
}

fn print(output: &mut Output, body: Value, confirmation: &str) -> Result<(), Error> {
    let note = without_lone_data(body);
    if output.mode().json {
        return Ok(output.document(&note)?);
    }
    output.record(&note, &super::notes::COLUMNS)?;
    output.flush()?;
    output.confirm(confirmation);

    Ok(())
}
