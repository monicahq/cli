// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica life-events types list` and `fields`: `/life-event-types`.

use serde_json::{Value, json};

use crate::api::{self, LifeEventTypeId, Paging};
use crate::cli::Context;
use crate::commands::{block_on, list, print_records};
use crate::error::Error;
use crate::output::{Column, Output, messages};

const TYPES: [Column; 3] = [
    Column {
        label: messages::LABEL_ID,
        pointer: "/id",
    },
    Column {
        label: messages::LABEL_NAME,
        pointer: "/attributes/name",
    },
    Column {
        label: messages::LABEL_ACTIVE,
        pointer: "/attributes/is_active",
    },
];

const FIELDS: [Column; 6] = [
    Column {
        label: messages::LABEL_SECTION,
        pointer: "/section",
    },
    Column {
        label: messages::LABEL_FIELD_ID,
        pointer: "/field_id",
    },
    Column {
        label: messages::LABEL_KEY,
        pointer: "/key",
    },
    Column {
        label: messages::LABEL_LABEL,
        pointer: "/label",
    },
    Column {
        label: messages::LABEL_TYPE,
        pointer: "/type",
    },
    Column {
        label: messages::LABEL_REQUIRED,
        pointer: "/is_required",
    },
];

/// Lists the life event types of the account, page by page.
pub(crate) fn list_types(
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let (_, client, _) = context.client()?;

    block_on(list(output, paging, &TYPES, async |page, limit| {
        api::life_events::types(&client, page, limit).await
    }))
}

/// Lists the fields a type asks for, one line each with its section.
pub(crate) fn fields(id: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let (_, client, _) = context.client()?;
    let kind = LifeEventTypeId::new(id);
    let body = block_on(async { Ok(api::life_events::type_fields(&client, &kind).await?) })?;

    if output.mode().json {
        return Ok(output.document(&body)?);
    }

    print_records(output, &json!({ "data": lines(&body) }), &FIELDS)
}

fn lines(body: &Value) -> Vec<Value> {
    let sections = body
        .get("data")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut lines = Vec::new();
    for section in sections {
        let fields = section
            .pointer("/attributes/fields")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        for field in fields {
            lines.push(json!({
                "section": section.pointer("/attributes/title"),
                "field_id": field.get("id"),
                "key": field.pointer("/attributes/key"),
                "label": field.pointer("/attributes/label"),
                "type": field.pointer("/attributes/type"),
                "is_required": field.pointer("/attributes/is_required"),
            }));
        }
    }

    lines
}
