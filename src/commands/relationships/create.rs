// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica relationships create`: `POST /vaults/{vault}/contacts/{contact}/relationships`.

use crate::api::relationships::NewRelationship;
use crate::api::{self, ContactId, RelationshipTypeId};
use crate::cli::{Context, CreateRelationship, input};
use crate::commands::{block_on, request_body};
use crate::error::Error;
use crate::output::{Output, messages, without_lone_data};

/// Links the contact to another one, from the flags or from the `--input` document.
pub(crate) fn run(
    arguments: CreateRelationship,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = match &arguments.input {
        Some(source) => input::read(source)?,
        None => request_body(&NewRelationship {
            relationship_type: arguments.relationship_type.map(RelationshipTypeId::new),
            other_contact: arguments.related_contact.map(ContactId::new),
            holds_role_a: arguments.holds_role_a,
        }),
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(arguments.contact);
    let created = without_lone_data(block_on(async {
        Ok(api::relationships::create(&client, &vault, &contact, body).await?)
    })?);

    if output.mode().json {
        return Ok(output.document(&created)?);
    }
    output.record(&created, &super::COLUMNS)?;
    output.flush()?;
    output.confirm(messages::RELATIONSHIP_CREATED);

    Ok(())
}
