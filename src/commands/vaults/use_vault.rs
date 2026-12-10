// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica vaults use`: check a vault exists, then make it the profile's default.

use serde_json::Value;

use crate::api::{self, VaultId};
use crate::cli::Context;
use crate::commands::block_on;
use crate::config::{self, Profile};
use crate::error::Error;
use crate::output::sanitize::{Lines, sanitize};
use crate::output::{Output, messages, without_lone_data};

/// Stores the id the API answered with, so a renamed vault stays selected; nothing changes in Monica.
pub(crate) fn run(id: &str, mut context: Context, output: &mut Output) -> Result<(), Error> {
    let (instance, client, _) = context.client()?;
    let vault = VaultId::new(id);
    let record = without_lone_data(block_on(async {
        Ok(api::vaults::show(&client, &vault).await?)
    })?);
    let stored = record
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or(id)
        .to_owned();
    let name = record
        .pointer("/attributes/name")
        .and_then(Value::as_str)
        .map_or_else(
            || stored.clone(),
            |name| sanitize(name, Lines::Single).into_owned(),
        );

    let profile = context
        .configuration
        .profiles
        .entry(context.profile.clone())
        .or_insert_with(|| Profile {
            url: instance.origin(),
            vault: None,
        });
    profile.vault = Some(stored);
    config::save(&context.directory, &context.configuration)?;

    if output.mode().json {
        output.document(&record)?;
    }
    output.confirm(&messages::vault_selected(&name, &context.profile));

    Ok(())
}
