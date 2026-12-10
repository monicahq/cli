// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The configuration file: profiles, their instance and their default vault.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use super::Error;

/// The file name of the configuration, inside the configuration directory.
const FILE_NAME: &str = "config.toml";

/// The profile used when none is named anywhere.
pub(crate) const DEFAULT_PROFILE: &str = "default";

/// The address of Monica Cloud.
pub(crate) const CLOUD_URL: &str = "https://my.monicahq.com";

/// Everything the configuration file holds.
#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Configuration {
    /// The profile used when no other is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) active_profile: Option<String>,
    /// The profiles, by name.
    #[serde(default)]
    pub(crate) profiles: BTreeMap<String, Profile>,
}

/// One instance and the vault used on it by default.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Profile {
    /// The origin of the instance.
    pub(crate) url: String,
    /// The vault used when no other is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) vault: Option<String>,
}

/// The address of a Monica instance, checked before it is stored or used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InstanceUrl {
    url: Url,
}

impl InstanceUrl {
    /// Accepts `https`, or `http` on a loopback host, without user information, query, fragment or path.
    pub(crate) fn parse(address: &str) -> Result<Self, Error> {
        let refuse = |reason: &str| Error::InvalidUrl {
            url: address.to_owned(),
            reason: reason.to_owned(),
        };
        let url = Url::parse(address.trim()).map_err(|_| refuse("it is not a valid URL"))?;

        match url.scheme() {
            "https" => {}
            "http" if is_loopback(url.host().as_ref()) => {}
            _ => return Err(refuse("only https is accepted, or http on this computer")),
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(refuse("it must not carry a user name or a password"));
        }
        if url.query().is_some() || url.fragment().is_some() {
            return Err(refuse("it must not carry a query or a fragment"));
        }
        if url.path() != "/" {
            return Err(refuse("give the address of the instance, without a path"));
        }

        Ok(Self { url })
    }

    /// The origin, as stored in the configuration: `https://my.monicahq.com`.
    pub(crate) fn origin(&self) -> String {
        self.url.origin().ascii_serialization()
    }

    /// The origin with its port, which names the keychain entry: `https://my.monicahq.com:443`.
    pub(crate) fn origin_with_port(&self) -> String {
        let port = self.url.port_or_known_default().unwrap_or_default();
        let host = self.url.host_str().unwrap_or_default();

        format!("{}://{host}:{port}", self.url.scheme())
    }

    /// The base of every API path: `https://my.monicahq.com/api/v1/`.
    pub(crate) fn api_base(&self) -> Url {
        let mut base = self.url.clone();
        base.set_path("/api/v1/");

        base
    }
}

/// Whether the host is this computer, the only place plain HTTP is accepted.
fn is_loopback(host: Option<&Host<&str>>) -> bool {
    match host {
        Some(Host::Domain(domain)) => *domain == "localhost",
        Some(Host::Ipv4(address)) => *address == std::net::Ipv4Addr::LOCALHOST,
        Some(Host::Ipv6(address)) => *address == std::net::Ipv6Addr::LOCALHOST,
        None => false,
    }
}

/// Refuses a profile name that is not 1 to 32 lowercase letters, digits, `-` or `_`.
pub(crate) fn validate_profile_name(name: &str) -> Result<(), Error> {
    let valid = (1..=32).contains(&name.len())
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        });
    if !valid {
        return Err(Error::InvalidProfileName(name.to_owned()));
    }

    Ok(())
}

/// The configuration directory: `MONICA_CONFIG_DIR`, or the platform's own.
pub(crate) fn directory(overridden: Option<PathBuf>) -> Result<PathBuf, Error> {
    if let Some(directory) = overridden {
        return Ok(directory);
    }

    directories::ProjectDirs::from("com", "monicahq", "monica-cli")
        .map(|directories| directories.config_dir().to_path_buf())
        .ok_or(Error::NoDirectory)
}

/// Reads the configuration, or an empty one when the file does not exist yet.
pub(crate) fn load(directory: &Path) -> Result<Configuration, Error> {
    let path = directory.join(FILE_NAME);
    if !path.exists() {
        return Ok(Configuration::default());
    }
    #[cfg(unix)]
    refuse_open_permissions(directory)?;
    #[cfg(unix)]
    refuse_open_permissions(&path)?;

    let text = fs::read_to_string(&path).map_err(|source| Error::Unreadable {
        path: path.clone(),
        reason: source.to_string(),
    })?;

    toml::from_str(&text).map_err(|source| Error::Unreadable {
        path,
        reason: source.message().to_owned(),
    })
}

/// Writes the configuration atomically, owner only, in a directory only the owner can enter.
pub(crate) fn save(directory: &Path, configuration: &Configuration) -> Result<(), Error> {
    let path = directory.join(FILE_NAME);
    let unwritable = |reason: String| Error::Unwritable {
        path: path.clone(),
        reason,
    };

    create_private_directory(directory).map_err(|source| unwritable(source.to_string()))?;
    #[cfg(unix)]
    refuse_open_permissions(directory)?;
    let text = toml::to_string(configuration).map_err(|source| unwritable(source.to_string()))?;

    let mut file = tempfile::NamedTempFile::new_in(directory)
        .map_err(|source| unwritable(source.to_string()))?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.as_file().sync_all())
        .map_err(|source| unwritable(source.to_string()))?;
    file.persist(&path)
        .map_err(|source| unwritable(source.error.to_string()))?;

    Ok(())
}

fn create_private_directory(directory: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);

    builder.create(directory)
}

/// Refuses a file or a directory that the group or other users can write: they would choose where the key goes.
#[cfg(unix)]
fn refuse_open_permissions(path: &Path) -> Result<(), Error> {
    use std::os::unix::fs::PermissionsExt;

    let metadata = fs::metadata(path).map_err(|source| Error::Unreadable {
        path: path.to_path_buf(),
        reason: source.to_string(),
    })?;
    if metadata.permissions().mode() & 0o022 != 0 {
        return Err(Error::TooOpen(path.to_path_buf()));
    }

    Ok(())
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use super::*;

    #[test]
    fn it_accepts_plain_http_on_this_computer_only() {
        assert!(InstanceUrl::parse("http://localhost:8080").is_ok());
        assert!(InstanceUrl::parse("http://127.0.0.1:8080").is_ok());
        assert!(InstanceUrl::parse("http://[::1]:8080").is_ok());
        assert!(InstanceUrl::parse("http://[::2]:8080").is_err());
        assert!(InstanceUrl::parse("http://monica.dundermifflin.com").is_err());
    }

    #[test]
    fn it_refuses_a_user_name_without_a_password() {
        assert!(InstanceUrl::parse("https://michael@monica.dundermifflin.com").is_err());
    }

    #[test]
    fn it_accepts_an_https_instance_and_keeps_its_origin() {
        let url = InstanceUrl::parse("https://monica.dundermifflin.com").unwrap();

        assert_eq!(url.origin(), "https://monica.dundermifflin.com");
        assert_eq!(
            url.origin_with_port(),
            "https://monica.dundermifflin.com:443"
        );
        assert_eq!(
            url.api_base().as_str(),
            "https://monica.dundermifflin.com/api/v1/"
        );
    }

    #[test]
    fn it_accepts_plain_http_on_this_computer() {
        let url = InstanceUrl::parse("http://127.0.0.1:8000").unwrap();

        assert_eq!(url.origin_with_port(), "http://127.0.0.1:8000");
    }

    #[test]
    fn it_refuses_plain_http_on_another_host() {
        let refused = InstanceUrl::parse("http://monica.dundermifflin.com");

        assert!(matches!(refused, Err(Error::InvalidUrl { .. })));
    }

    #[test]
    fn it_refuses_an_address_carrying_user_information() {
        let refused = InstanceUrl::parse("https://michael:prisonmike@monica.dundermifflin.com");

        assert!(matches!(refused, Err(Error::InvalidUrl { .. })));
    }

    #[test]
    fn it_refuses_an_address_with_a_query_a_fragment_or_a_path() {
        for address in [
            "https://monica.dundermifflin.com/?branch=scranton",
            "https://monica.dundermifflin.com/#sales",
            "https://monica.dundermifflin.com/monica",
        ] {
            let refused = InstanceUrl::parse(address);

            assert!(
                matches!(refused, Err(Error::InvalidUrl { .. })),
                "{address}"
            );
        }
    }

    #[test]
    fn it_refuses_a_profile_name_with_capitals_or_spaces() {
        assert!(validate_profile_name("scranton-branch_2").is_ok());
        assert!(validate_profile_name("Scranton").is_err());
        assert!(validate_profile_name("dunder mifflin").is_err());
        assert!(validate_profile_name("").is_err());
    }

    #[test]
    fn it_reads_an_empty_configuration_when_the_file_does_not_exist() {
        let directory = tempfile::tempdir().unwrap();

        let configuration = load(directory.path()).unwrap();

        assert_eq!(configuration, Configuration::default());
    }

    #[test]
    fn it_writes_and_reads_back_the_profiles() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("monica");
        let mut configuration = Configuration {
            active_profile: Some("work".to_owned()),
            ..Configuration::default()
        };
        configuration.profiles.insert(
            "work".to_owned(),
            Profile {
                url: "https://monica.dundermifflin.com".to_owned(),
                vault: Some("dunder-mifflin".to_owned()),
            },
        );

        save(&path, &configuration).unwrap();

        assert_eq!(load(&path).unwrap(), configuration);
    }

    #[cfg(unix)]
    #[test]
    fn it_writes_the_file_for_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("monica");

        save(&path, &Configuration::default()).unwrap();

        let file = fs::metadata(path.join(FILE_NAME))
            .unwrap()
            .permissions()
            .mode();
        let folder = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(file & 0o777, 0o600);
        assert_eq!(folder & 0o777, 0o700);
    }

    #[cfg(unix)]
    #[test]
    fn it_refuses_a_file_other_users_can_write() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("monica");
        save(&path, &Configuration::default()).unwrap();
        fs::set_permissions(path.join(FILE_NAME), fs::Permissions::from_mode(0o666)).unwrap();

        let refused = load(&path);

        assert!(matches!(refused, Err(Error::TooOpen(_))));
    }
}
