// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica relationships list`: `GET /vaults/{vault}/contacts/{contact}/relationships`.

use crate::api::{self, ContactId, Paging};
use crate::cli::Context;
use crate::commands::{block_on, list};
use crate::error::Error;
use crate::output::Output;

/// Lists the relationships of a contact, page by page.
pub(crate) fn run(
    contact: &str,
    paging: Paging,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    let contact = ContactId::new(contact);

    block_on(list(
        output,
        paging,
        &super::COLUMNS,
        async |page, limit| api::relationships::list(&client, &vault, &contact, page, limit).await,
    ))
}
