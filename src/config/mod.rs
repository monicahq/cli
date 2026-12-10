// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the CLI keeps on this computer: the configuration file and the key in the keychain.

mod keychain;
mod profile;

use std::path::PathBuf;

pub(crate) use keychain::Keychain;
pub(crate) use profile::{
    CLOUD_URL, Configuration, DEFAULT_PROFILE, InstanceUrl, Profile, directory, load, save,
    validate_profile_name,
};

use crate::output::messages;

/// A failure of the configuration file or of the keychain.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// No configuration directory could be found for this user.
    #[error("{}", messages::NO_CONFIGURATION_DIRECTORY)]
    NoDirectory,
    /// The configuration file exists but could not be read or parsed.
    #[error("{} {} ({reason})", messages::CONFIGURATION_UNREADABLE, path.display())]
    Unreadable { path: PathBuf, reason: String },
    /// The configuration file could not be written.
    #[error("{} {} ({reason})", messages::CONFIGURATION_UNWRITABLE, path.display())]
    Unwritable { path: PathBuf, reason: String },
    /// The configuration file or its directory can be changed by other users.
    #[cfg(unix)]
    #[error("{}", messages::configuration_too_open(&.0.display().to_string()))]
    TooOpen(PathBuf),
    /// An instance address that is not accepted.
    #[error("{}", messages::invalid_url(url, reason))]
    InvalidUrl { url: String, reason: String },
    /// A profile name that is not accepted.
    #[error("{}", messages::invalid_profile_name(.0))]
    InvalidProfileName(String),
    /// A profile that does not exist.
    #[error("{}", messages::unknown_profile(.0))]
    UnknownProfile(String),
    /// The keychain of this system cannot be reached.
    #[error("{}", messages::KEYCHAIN_UNAVAILABLE)]
    KeychainUnavailable,
    /// The keychain refused an operation.
    #[error("{}", messages::keychain_failed(.0))]
    Keychain(String),
}

impl Error {
    /// The exit code of the failure: a usage error for what the user typed, unexpected otherwise.
    pub(crate) fn exit_code(&self) -> u8 {
        match self {
            Self::InvalidUrl { .. } | Self::InvalidProfileName(_) | Self::UnknownProfile(_) => 2,
            Self::NoDirectory
            | Self::Unreadable { .. }
            | Self::Unwritable { .. }
            | Self::KeychainUnavailable
            | Self::Keychain(_) => 1,
            #[cfg(unix)]
            Self::TooOpen(_) => 1,
        }
    }
}
