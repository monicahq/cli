// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The API key in the operating system's keychain, one entry per instance.

use std::sync::Arc;

use keyring_core::{CredentialStore, Entry};
use secrecy::{ExposeSecret, SecretString};

use super::{Error, InstanceUrl};

/// The service every entry of the CLI is filed under.
const SERVICE: &str = "monica-cli";

/// A credential store: the platform's, or an in memory one in tests.
#[derive(Clone)]
pub(crate) struct Keychain {
    store: Arc<CredentialStore>,
}

impl std::fmt::Debug for Keychain {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Keychain").finish_non_exhaustive()
    }
}

impl Keychain {
    /// The keychain of this operating system.
    pub(crate) fn platform() -> Result<Self, Error> {
        platform_store().map(|store| Self { store })
    }

    /// A keychain that keeps nothing beyond the process, for tests.
    #[cfg(test)]
    pub(crate) fn in_memory() -> Self {
        let store: Arc<CredentialStore> = keyring_core::mock::Store::new()
            .unwrap_or_else(|_| unreachable!("the mock store cannot fail to build"));

        Self { store }
    }

    /// The key stored for the instance, if any.
    pub(crate) fn key(&self, instance: &InstanceUrl) -> Result<Option<SecretString>, Error> {
        match self.entry(instance)?.get_password() {
            Ok(key) => Ok(Some(SecretString::from(key))),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(error) => Err(keychain_error(&error)),
        }
    }

    /// Stores the key for the instance, replacing the one already there.
    pub(crate) fn store_key(
        &self,
        instance: &InstanceUrl,
        key: &SecretString,
    ) -> Result<(), Error> {
        self.entry(instance)?
            .set_password(key.expose_secret())
            .map_err(|error| keychain_error(&error))
    }

    /// Deletes the key of the instance. Answers whether there was one.
    pub(crate) fn delete_key(&self, instance: &InstanceUrl) -> Result<bool, Error> {
        match self.entry(instance)?.delete_credential() {
            Ok(()) => Ok(true),
            Err(keyring_core::Error::NoEntry) => Ok(false),
            Err(error) => Err(keychain_error(&error)),
        }
    }

    fn entry(&self, instance: &InstanceUrl) -> Result<Entry, Error> {
        #[cfg(test)]
        assert!(
            tokio::runtime::Handle::try_current().is_err(),
            "the keychain was used inside a runtime, which the Secret Service store of Linux refuses"
        );

        Entry::new_in_store(&self.store, SERVICE, &instance.origin_with_port())
            .map_err(|error| keychain_error(&error))
    }
}

fn keychain_error(error: &keyring_core::Error) -> Error {
    match error {
        keyring_core::Error::NoStorageAccess(_) | keyring_core::Error::NoDefaultStore => {
            Error::KeychainUnavailable
        }
        other => Error::Keychain(other.to_string()),
    }
}

fn platform_store() -> Result<Arc<CredentialStore>, Error> {
    #[cfg(target_os = "macos")]
    let store = apple_native_keyring_store::keychain::Store::new();
    #[cfg(target_os = "windows")]
    let store = windows_native_keyring_store::store::Store::new();
    #[cfg(target_os = "linux")]
    let store = zbus_secret_service_keyring_store::store::Store::new();
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    let store: Result<Arc<CredentialStore>, keyring_core::Error> =
        Err(keyring_core::Error::NoDefaultStore);

    store
        .map(|store| -> Arc<CredentialStore> { store })
        .map_err(|error| keychain_error(&error))
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use super::*;

    fn scranton() -> InstanceUrl {
        InstanceUrl::parse("https://monica.dundermifflin.com").unwrap()
    }

    #[test]
    fn it_shows_nothing_of_the_store_when_debugged() {
        assert_eq!(format!("{:?}", Keychain::in_memory()), "Keychain { .. }");
    }

    #[test]
    fn it_answers_no_key_before_one_is_stored() {
        let keychain = Keychain::in_memory();

        let key = keychain.key(&scranton()).unwrap();

        assert!(key.is_none());
    }

    #[test]
    fn it_reads_back_the_key_it_stored() {
        let keychain = Keychain::in_memory();
        keychain
            .store_key(&scranton(), &SecretString::from("sk-canary-dunder-mifflin"))
            .unwrap();

        let key = keychain.key(&scranton()).unwrap().unwrap();

        assert_eq!(key.expose_secret(), "sk-canary-dunder-mifflin");
    }

    #[test]
    fn it_files_the_key_under_the_instance_so_another_host_gets_none() {
        let keychain = Keychain::in_memory();
        keychain
            .store_key(&scranton(), &SecretString::from("sk-canary-dunder-mifflin"))
            .unwrap();
        let stamford = InstanceUrl::parse("https://monica.stamford.example").unwrap();

        let key = keychain.key(&stamford).unwrap();

        assert!(key.is_none());
    }

    #[test]
    fn it_deletes_the_key_and_says_whether_there_was_one() {
        let keychain = Keychain::in_memory();
        keychain
            .store_key(&scranton(), &SecretString::from("sk-canary-dunder-mifflin"))
            .unwrap();

        assert!(keychain.delete_key(&scranton()).unwrap());
        assert!(!keychain.delete_key(&scranton()).unwrap());
        assert!(keychain.key(&scranton()).unwrap().is_none());
    }
}
