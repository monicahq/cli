// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica auth status`: the profile, the instance, the vault and who the key belongs to.

use serde_json::json;

use crate::api;
use crate::cli::{Context, KeySource};
use crate::commands::block_on;
use crate::error::Error;
use crate::output::{Column, Output, messages, without_lone_data};

const COLUMNS: [Column; 6] = [
    Column {
        label: messages::LABEL_PROFILE,
        pointer: "/profile",
    },
    Column {
        label: messages::LABEL_INSTANCE,
        pointer: "/instance",
    },
    Column {
        label: messages::LABEL_VAULT,
        pointer: "/vault",
    },
    Column {
        label: messages::LABEL_NAME,
        pointer: "/name",
    },
    Column {
        label: messages::LABEL_EMAIL,
        pointer: "/user/attributes/email",
    },
    Column {
        label: messages::LABEL_KEY_SOURCE,
        pointer: "/key",
    },
];

/// Asks `GET /me` who the key belongs to; the key itself is never printed.
pub(crate) fn run(context: &Context, output: &mut Output) -> Result<(), Error> {
    let (instance, client, source) = context.client()?;
    let user = without_lone_data(block_on(async { Ok(api::me::show(&client).await?) })?);
    let vault = context.vault().ok().map(|vault| vault.as_str().to_owned());

    if output.mode().json {
        let source = match source {
            KeySource::Environment => "environment",
            KeySource::Keychain => "keychain",
        };
        let status = json!({
            "profile": context.profile,
            "instance": instance.origin(),
            "vault": vault,
            "key": source,
            "user": user,
        });
        return Ok(output.document(&status)?);
    }

    let source = match source {
        KeySource::Environment => messages::KEY_FROM_ENVIRONMENT,
        KeySource::Keychain => messages::KEY_FROM_KEYCHAIN,
    };
    let status = json!({
        "profile": context.profile,
        "instance": instance.origin(),
        "vault": vault.as_deref().unwrap_or(messages::NONE),
        "name": super::full_name(&user),
        "user": user,
        "key": source,
    });

    Ok(output.record(&status, &COLUMNS)?)
}
