// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts update`: `PUT /vaults/{vault}/contacts/{contact}/name`.

use crate::api::{self, ContactId};
use crate::cli::{self, Context, UpdateContact, input};
use crate::commands::{block_on, request_body};
use crate::error::Error;
use crate::output::{Output, messages};

/// Changes the name fields the flags or the `--input` document name, and keeps the others.
pub(crate) fn run(
    arguments: UpdateContact,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = if let Some(source) = &arguments.input {
        input::read(source)?
    } else {
        let change = super::name(arguments.name, &arguments.clear);
        if change.is_empty() {
            return Err(cli::Error::NothingToChange.into());
        }
        request_body(&change)
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(arguments.id);
    let updated =
        block_on(async { Ok(api::contacts::update_name(&client, &vault, &contact, body).await?) })?;

    super::print(output, updated, Some(messages::CONTACT_UPDATED))
}
