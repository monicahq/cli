// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica contacts show`: `GET /vaults/{vault}/contacts/{contact}`.

use crate::api::{self, ContactId};
use crate::cli::Context;
use crate::commands::block_on;
use crate::error::Error;
use crate::output::Output;

/// Shows one contact.
pub(crate) fn run(id: &str, context: &Context, output: &mut Output) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(id);
    let body = block_on(async { Ok(api::contacts::show(&client, &vault, &contact).await?) })?;

    super::print(output, body, None)
}
