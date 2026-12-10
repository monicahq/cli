// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica relationships delete`: `DELETE /vaults/{vault}/contacts/{contact}/relationships/{id}`.

use crate::api::{self, ContactId, RelationshipId};
use crate::cli::{Context, confirm};
use crate::commands::block_on;
use crate::error::Error;
use crate::output::{Output, messages};

/// Deletes a relationship once `--yes` or the person allowed it.
pub(crate) fn run(
    id: &str,
    contact: &str,
    yes: bool,
    context: &Context,
    output: &mut Output,
) -> Result<(), Error> {
    let vault = context.vault()?;
    let (_, client, _) = context.client()?;
    confirm(
        &messages::delete_relationship_question(id),
        yes,
        output.mode().interactive,
    )?;
    let contact = ContactId::new(contact);
    let relationship = RelationshipId::new(id);
    block_on(async {
        Ok(api::relationships::delete(&client, &vault, &contact, &relationship).await?)
    })?;
    output.confirm(&messages::relationship_deleted(id));

    Ok(())
}
