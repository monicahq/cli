// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica profiles list`: the profiles of the configuration file.

use serde_json::{Value, json};

use crate::cli::Context;
use crate::config::DEFAULT_PROFILE;
use crate::error::Error;
use crate::output::{Column, Output, messages};

const COLUMNS: [Column; 4] = [
    Column {
        label: messages::LABEL_PROFILE,
        pointer: "/name",
    },
    Column {
        label: messages::LABEL_INSTANCE,
        pointer: "/url",
    },
    Column {
        label: messages::LABEL_VAULT,
        pointer: "/vault",
    },
    Column {
        label: messages::LABEL_ACTIVE,
        pointer: "/active",
    },
];

/// Lists the profiles; nothing is asked of the API. Without an active one, `default` is.
pub(crate) fn run(context: &Context, output: &mut Output) -> Result<(), Error> {
    let active = context
        .configuration
        .active_profile
        .as_deref()
        .unwrap_or(DEFAULT_PROFILE);
    let profiles: Vec<Value> = context
        .configuration
        .profiles
        .iter()
        .map(|(name, profile)| {
            json!({
                "name": name,
                "url": profile.url,
                "vault": profile.vault,
                "active": name == active,
            })
        })
        .collect();

    if output.mode().json {
        return Ok(output.document(&Value::Array(profiles))?);
    }
    if profiles.is_empty() {
        output.confirm(messages::NO_PROFILES);
    }

    Ok(output.table(&profiles, &COLUMNS, true)?)
}
