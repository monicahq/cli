// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica auth logout`: delete the key of the profile's instance from the keychain.

use crate::cli::Context;
use crate::error::Error;
use crate::output::{Output, messages};

/// Deletes the key from this computer only; the key is not revoked in Monica.
pub(crate) fn run(context: &Context, output: &mut Output) -> Result<(), Error> {
    let instance = context.instance()?;

    if context.keychain()?.delete_key(&instance)? {
        output.confirm(messages::SIGNED_OUT);
    } else {
        output.confirm(messages::NOTHING_TO_SIGN_OUT);
    }

    Ok(())
}
