// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica profiles switch`: make a profile the active one.

use crate::cli::Context;
use crate::config::{self, validate_profile_name};
use crate::error::Error;
use crate::output::{Output, messages};

/// Makes an existing profile the active one.
pub(crate) fn run(name: &str, mut context: Context, output: &mut Output) -> Result<(), Error> {
    validate_profile_name(name)?;
    if !context.configuration.profiles.contains_key(name) {
        return Err(config::Error::UnknownProfile(name.to_owned()).into());
    }

    context.configuration.active_profile = Some(name.to_owned());
    config::save(&context.directory, &context.configuration)?;
    output.confirm(&messages::profile_switched(name));

    Ok(())
}
