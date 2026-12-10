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

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use secrecy::SecretString;

    use super::*;
    use crate::cli::{Environment, GlobalOptions};
    use crate::config::{InstanceUrl, Keychain};
    use crate::output::Mode;

    fn signed_in(directory: &tempfile::TempDir, keychain: &Keychain) -> Context {
        let global = GlobalOptions {
            json: false,
            profile: None,
            vault: None,
            no_interaction: true,
            quiet: true,
            verbose: false,
            no_color: true,
        };
        let environment = Environment {
            url: Some("https://monica.dundermifflin.com".to_owned()),
            config_directory: Some(directory.path().to_path_buf()),
            ..Environment::default()
        };

        Context::load(global, environment)
            .unwrap()
            .with_keychain(keychain.clone())
    }

    #[test]
    fn it_removes_the_key_of_the_instance_from_this_computer() {
        let directory = tempfile::tempdir().unwrap();
        let keychain = Keychain::in_memory();
        let scranton = InstanceUrl::parse("https://monica.dundermifflin.com").unwrap();
        keychain
            .store_key(&scranton, &SecretString::from("sk-canary-dunder-mifflin"))
            .unwrap();
        let context = signed_in(&directory, &keychain);
        let mut output = Output::new(Mode::detect(&context.global, &context.environment));

        run(&context, &mut output).unwrap();

        assert!(keychain.key(&scranton).unwrap().is_none());
    }

    #[test]
    fn it_succeeds_when_no_key_was_stored() {
        let directory = tempfile::tempdir().unwrap();
        let context = signed_in(&directory, &Keychain::in_memory());
        let mut output = Output::new(Mode::detect(&context.global, &context.environment));

        let result = run(&context, &mut output);

        assert!(result.is_ok());
    }
}
