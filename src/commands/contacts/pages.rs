// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts pages`: `GET /vaults/{vault}/contacts/{contact}/pages`.

use serde_json::{Value, json};

use crate::api::{self, ContactId};
use crate::cli::Context;
use crate::commands::block_on;
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

const COLUMNS: [Column; 6] = [
    Column {
        label: messages::LABEL_PAGE,
        pointer: "/page",
    },
    Column {
        label: messages::LABEL_SECTION_ID,
        pointer: "/section_id",
    },
    Column {
        label: messages::LABEL_SECTION,
        pointer: "/section",
    },
    Column {
        label: messages::LABEL_FIELD_ID,
        pointer: "/field_id",
    },
    Column {
        label: messages::LABEL_FIELD,
        pointer: "/field",
    },
    Column {
        label: messages::LABEL_VALUE,
        pointer: "/value",
    },
];

/// Lists every field of a contact's template, one line each, with its section.
pub(crate) fn run(id: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(id);
    let body = without_lone_data(block_on(async {
        Ok(api::contacts::pages(&client, &vault, &contact).await?)
    })?);

    if output.mode().json {
        return Ok(output.document(&body)?);
    }

    Ok(output.table(&fields(&body), &COLUMNS, true)?)
}

/// One line per field, naming its page and its section.
fn fields(body: &Value) -> Vec<Value> {
    let mut lines = Vec::new();
    for page in items(body, "/attributes/pages") {
        for section in items(page, "/sections") {
            for field in items(section, "/fields") {
                lines.push(json!({
                    "page": page.get("label"),
                    "section_id": section.get("id"),
                    "section": section.get("title"),
                    "field_id": field.get("id"),
                    "field": field.get("label"),
                    "value": field.get("value"),
                }));
            }
        }
    }

    lines
}

fn items<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
