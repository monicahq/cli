// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts sections update`: `PUT /vaults/{vault}/contacts/{contact}/sections/{section}`.

use std::path::Path;

use crate::api::{self, ContactId, SectionId};
use crate::cli::{Context, input};
use crate::commands::block_on;
use crate::error::Error;
use crate::output::{Output, messages};

/// Writes the values of one section from the `--input` document.
pub(crate) fn run(
    id: &str,
    section: &str,
    source: &Path,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let body = input::read(source)?;
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(id);
    let section = SectionId::new(section);
    let updated = block_on(async {
        Ok(api::contacts::update_section(&client, &vault, &contact, &section, body).await?)
    })?;

    super::print(output, updated, Some(messages::CONTACT_UPDATED))
}
