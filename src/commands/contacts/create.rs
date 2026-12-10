// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts create`: `POST /vaults/{vault}/contacts`.

use crate::api::{self, contacts::NewContact};
use crate::cli::{ClearNameOptions, Context, CreateContact, input};
use crate::commands::{block_on, request_body};
use crate::error::Error;
use crate::output::{Output, messages};

/// Creates a contact from the flags or from the `--input` document.
pub(crate) fn run(
    arguments: CreateContact,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = match &arguments.input {
        Some(source) => input::read(source)?,
        None => request_body(&NewContact {
            name: super::name(arguments.name, &ClearNameOptions::default()),
            structure_version_id: arguments.template_version,
        }),
    };
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let created = block_on(async { Ok(api::contacts::create(&client, &vault, body).await?) })?;

    super::print(output, created, Some(messages::CONTACT_CREATED))
}
