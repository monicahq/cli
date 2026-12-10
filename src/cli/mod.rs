// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The arguments the `monica` command accepts, and the context they resolve to.

mod auth;
mod completions;
mod confirm;
mod contacts;
pub(crate) mod input;
mod keep_in_touch;
mod knowledge;
mod life_events;
mod profiles;
mod relationships;
mod reminders;
mod vaults;

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use secrecy::SecretString;

pub(crate) use auth::{AuthCommand, LoginArguments};
pub(crate) use completions::Shell;
pub(crate) use confirm::{confirm, prompt_error};
pub(crate) use contacts::{
    ClearNameOptions, ContactsCommand, CreateContact, NameOptions, SectionsCommand, UpdateContact,
};
pub(crate) use keep_in_touch::KeepInTouchCommand;
pub(crate) use knowledge::{FoldersCommand, KnowledgeCommand, NoteOptions, NotesCommand};
pub(crate) use life_events::{
    CreateLifeEvent, LifeEventOptions, LifeEventTypesCommand, LifeEventsCommand, UpdateLifeEvent,
};
pub(crate) use profiles::ProfilesCommand;
pub(crate) use relationships::{
    CreateRelationship, RelationshipTypesCommand, RelationshipsCommand,
};
pub(crate) use reminders::{CreateReminder, ReminderOptions, RemindersCommand, UpdateReminder};
pub(crate) use vaults::VaultsCommand;

use crate::api::{Client, Paging, VaultId};
use crate::config::{
    self, Configuration, DEFAULT_PROFILE, InstanceUrl, Keychain, validate_profile_name,
};
use crate::output::messages;

/// The arguments of the `monica` command.
#[derive(Debug, Parser)]
#[command(
    name = "monica",
    version,
    about = "Command line client for Monica, the personal relationship manager",
    arg_required_else_help = true
)]
pub(crate) struct Arguments {
    /// The options every command accepts.
    #[command(flatten)]
    pub(crate) global: GlobalOptions,
    /// The command to run.
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// The options every command accepts.
#[derive(Debug, Clone, Args)]
#[command(next_help_heading = "Global options")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per command line flag"
)]
pub(crate) struct GlobalOptions {
    /// Print data as JSON: the API's body, without a lone data wrapper
    #[arg(long, global = true)]
    pub(crate) json: bool,
    /// Use this profile instead of the active one
    #[arg(long, global = true, value_name = "NAME")]
    pub(crate) profile: Option<String>,
    /// Use this vault instead of the profile's default one
    #[arg(long, global = true, value_name = "ID")]
    pub(crate) vault: Option<String>,
    /// Never ask a question; fail with exit code 2 instead
    #[arg(long, global = true)]
    pub(crate) no_interaction: bool,
    /// Print no confirmation
    #[arg(long, short, global = true)]
    pub(crate) quiet: bool,
    /// Print the method, path, status, duration and request id of each request on stderr
    #[arg(long, short, global = true)]
    pub(crate) verbose: bool,
    /// Draw nothing in colour or bold
    #[arg(long, global = true)]
    pub(crate) no_color: bool,
}

/// The commands, one group per resource.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Sign in, sign out, and see who you are signed in as
    #[command(subcommand)]
    Auth(AuthCommand),
    /// List the profiles and choose the active one
    #[command(subcommand)]
    Profiles(ProfilesCommand),
    /// List the vaults and choose the default one
    #[command(subcommand)]
    Vaults(VaultsCommand),
    /// List, search, read, create and update contacts
    #[command(subcommand)]
    Contacts(ContactsCommand),
    /// List relationship types, and link contacts to each other
    #[command(subcommand)]
    Relationships(RelationshipsCommand),
    /// Keep folders and Markdown notes
    #[command(subcommand)]
    Knowledge(KnowledgeCommand),
    /// Record life events with contacts
    #[command(subcommand)]
    LifeEvents(LifeEventsCommand),
    /// List reminders and set reminders on contacts
    #[command(subcommand)]
    Reminders(RemindersCommand),
    /// See whom to reach out to, and snooze a contact
    #[command(subcommand)]
    KeepInTouch(KeepInTouchCommand),
    /// Print the completion script of a shell
    #[command(
        long_about = "Print the completion script of a shell: bash, zsh or fish. The script \
        completes commands and flags; it never asks Monica for values.\n\n\
        Example:\n  monica completions zsh > \"${fpath[1]}/_monica\""
    )]
    Completions {
        /// The shell to write the script for
        #[arg(value_enum)]
        shell: Shell,
    },
}

/// The paging options of a list command.
#[derive(Debug, Clone, Copy, Args)]
pub(crate) struct PagingOptions {
    /// The page to print, from 1
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    page: Option<u32>,
    /// How many records a page holds; Monica caps it at 100
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    limit: Option<u32>,
    /// Print every page, one after the other
    #[arg(long)]
    all: bool,
}

impl From<PagingOptions> for Paging {
    fn from(options: PagingOptions) -> Self {
        Self {
            page: options.page,
            limit: options.limit,
            all: options.all,
        }
    }
}

/// The variables the CLI reads, read once. An empty variable counts as unset.
#[derive(Debug, Default)]
pub(crate) struct Environment {
    /// `MONICA_URL`.
    pub(crate) url: Option<String>,
    /// `MONICA_API_KEY`.
    pub(crate) api_key: Option<SecretString>,
    /// `MONICA_PROFILE`.
    pub(crate) profile: Option<String>,
    /// `MONICA_VAULT`.
    pub(crate) vault: Option<String>,
    /// `MONICA_CONFIG_DIR`.
    pub(crate) config_directory: Option<PathBuf>,
    /// `NO_COLOR`.
    pub(crate) no_color: bool,
    /// `COLUMNS`.
    pub(crate) columns: Option<usize>,
}

impl Environment {
    /// Reads the variables of this process.
    pub(crate) fn read() -> Self {
        let text = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());

        Self {
            url: text("MONICA_URL"),
            api_key: text("MONICA_API_KEY").map(SecretString::from),
            profile: text("MONICA_PROFILE"),
            vault: text("MONICA_VAULT"),
            config_directory: std::env::var_os("MONICA_CONFIG_DIR")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from),
            no_color: text("NO_COLOR").is_some(),
            columns: text("COLUMNS").and_then(|columns| columns.parse().ok()),
        }
    }
}

/// Where a key comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeySource {
    /// `MONICA_API_KEY`.
    Environment,
    /// The keychain entry of the instance.
    Keychain,
}

/// The options, the environment and the configuration, resolved in that order of precedence.
#[derive(Debug)]
pub(crate) struct Context {
    /// The options of the command line.
    pub(crate) global: GlobalOptions,
    /// The variables of the process.
    pub(crate) environment: Environment,
    /// The configuration directory.
    pub(crate) directory: PathBuf,
    /// The configuration file.
    pub(crate) configuration: Configuration,
    /// The profile in use: `--profile`, then `MONICA_PROFILE`, then the active one, then `default`.
    pub(crate) profile: String,
    /// The keychain tests put in place of the platform's.
    keychain: Option<Keychain>,
}

impl Context {
    /// Reads the configuration and settles the profile.
    pub(crate) fn load(
        global: GlobalOptions,
        environment: Environment,
    ) -> Result<Self, crate::error::Error> {
        let directory = config::directory(environment.config_directory.clone())?;
        let configuration = config::load(&directory)?;
        let profile = global
            .profile
            .clone()
            .or_else(|| environment.profile.clone())
            .or_else(|| configuration.active_profile.clone())
            .unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
        validate_profile_name(&profile)?;

        Ok(Self {
            global,
            environment,
            directory,
            configuration,
            profile,
            keychain: None,
        })
    }

    /// Uses this keychain instead of the platform's, so a test never touches the real one.
    #[cfg(test)]
    pub(crate) fn with_keychain(mut self, keychain: Keychain) -> Self {
        self.keychain = Some(keychain);
        self
    }

    /// The keychain of this operating system, opened when a command first needs it.
    pub(crate) fn keychain(&self) -> Result<Keychain, config::Error> {
        match &self.keychain {
            Some(keychain) => Ok(keychain.clone()),
            None => Keychain::platform(),
        }
    }

    /// The instance: `MONICA_URL`, then the profile's.
    pub(crate) fn instance(&self) -> Result<InstanceUrl, crate::error::Error> {
        if let Some(url) = &self.environment.url {
            return Ok(InstanceUrl::parse(url)?);
        }
        let Some(profile) = self.configuration.profiles.get(&self.profile) else {
            return Err(Error::NotSignedIn.into());
        };

        Ok(InstanceUrl::parse(&profile.url)?)
    }

    /// The vault: `--vault`, then `MONICA_VAULT`, then the profile's default.
    pub(crate) fn vault(&self) -> Result<VaultId, Error> {
        self.global
            .vault
            .clone()
            .or_else(|| self.environment.vault.clone())
            .or_else(|| {
                self.configuration
                    .profiles
                    .get(&self.profile)
                    .and_then(|profile| profile.vault.clone())
            })
            .map(VaultId::new)
            .ok_or(Error::NoVault)
    }

    /// A client for the instance, with `MONICA_API_KEY` or the key the keychain holds for it.
    pub(crate) fn client(&self) -> Result<(InstanceUrl, Client, KeySource), crate::error::Error> {
        let instance = self.instance()?;
        if let Some(key) = &self.environment.api_key {
            let client = Client::new(&instance, key, self.global.verbose)?;
            return Ok((instance, client, KeySource::Environment));
        }

        let key = self.keychain()?.key(&instance)?.ok_or(Error::NotSignedIn)?;
        let client = Client::new(&instance, &key, self.global.verbose)?;

        Ok((instance, client, KeySource::Keychain))
    }
}

/// A command that cannot run as it was asked.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// No key for the instance, or no instance at all.
    #[error("{}", messages::NOT_SIGNED_IN)]
    NotSignedIn,
    /// The command needs a vault and none was named.
    #[error("{}", messages::NO_VAULT)]
    NoVault,
    /// Signing in needs a terminal and there is none.
    #[error("{}", messages::NO_TERMINAL_FOR_LOGIN)]
    NoTerminalForLogin,
    /// A question could not be asked.
    #[error("{}", messages::PROMPT_FAILED)]
    Prompt,
    /// A destructive command without `--yes` and without a terminal to ask on.
    #[error("{}", messages::NOT_CONFIRMED)]
    NotConfirmed,
    /// The person answered no.
    #[error("{}", messages::DECLINED)]
    Declined,
    /// An update that names no field.
    #[error("{}", messages::NOTHING_TO_CHANGE)]
    NothingToChange,
    /// The `--input` document could not be read.
    #[error("{}", messages::input_unreadable(name, reason))]
    InputUnreadable {
        /// The file, or `-` for stdin.
        name: String,
        /// Why it could not be read.
        reason: String,
    },
    /// The `--input` document is not a JSON object.
    #[error("{}", messages::input_not_an_object(name))]
    InputNotAnObject {
        /// The file, or `-` for stdin.
        name: String,
    },
    /// The text of a note is not UTF-8.
    #[error("{}", messages::input_not_text(name))]
    InputNotText {
        /// The file, or `-` for stdin.
        name: String,
    },
    /// The `--input` document is larger than the cap.
    #[error("{}", messages::input_too_large(name))]
    InputTooLarge {
        /// The file, or `-` for stdin.
        name: String,
    },
}

impl Error {
    /// The exit code: 3 for authentication, 2 for what the command line lacks, 1 otherwise.
    pub(crate) fn exit_code(&self) -> u8 {
        match self {
            Self::NotSignedIn => 3,
            Self::NoVault
            | Self::NoTerminalForLogin
            | Self::NotConfirmed
            | Self::NothingToChange
            | Self::InputUnreadable { .. }
            | Self::InputNotAnObject { .. }
            | Self::InputNotText { .. }
            | Self::InputTooLarge { .. } => 2,
            Self::Prompt | Self::Declined => 1,
        }
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use secrecy::ExposeSecret;

    use super::*;
    use crate::config::Profile;

    fn global(vault: Option<&str>) -> GlobalOptions {
        GlobalOptions {
            json: false,
            profile: None,
            vault: vault.map(str::to_owned),
            no_interaction: true,
            quiet: false,
            verbose: false,
            no_color: false,
        }
    }

    fn context(
        directory: &tempfile::TempDir,
        vault: Option<&str>,
        environment: Environment,
    ) -> Context {
        let environment = Environment {
            config_directory: Some(directory.path().to_path_buf()),
            ..environment
        };

        Context::load(global(vault), environment).unwrap()
    }

    fn configure(directory: &tempfile::TempDir, url: &str, vault: Option<&str>) {
        let mut configuration = Configuration::default();
        configuration.profiles.insert(
            DEFAULT_PROFILE.to_owned(),
            Profile {
                url: url.to_owned(),
                vault: vault.map(str::to_owned),
            },
        );
        config::save(directory.path(), &configuration).unwrap();
    }

    #[test]
    fn it_takes_the_vault_option_before_the_environment_and_the_profile() {
        let directory = tempfile::tempdir().unwrap();
        configure(&directory, "https://my.monicahq.com", Some("profile-vault"));
        let environment = Environment {
            vault: Some("environment-vault".to_owned()),
            ..Environment::default()
        };

        let context = context(&directory, Some("option-vault"), environment);

        assert_eq!(context.vault().unwrap().as_str(), "option-vault");
    }

    #[test]
    fn it_takes_the_environment_vault_before_the_profile() {
        let directory = tempfile::tempdir().unwrap();
        configure(&directory, "https://my.monicahq.com", Some("profile-vault"));
        let environment = Environment {
            vault: Some("environment-vault".to_owned()),
            ..Environment::default()
        };

        let context = context(&directory, None, environment);

        assert_eq!(context.vault().unwrap().as_str(), "environment-vault");
    }

    #[test]
    fn it_exits_with_code_2_when_no_vault_is_named() {
        let directory = tempfile::tempdir().unwrap();
        configure(&directory, "https://my.monicahq.com", None);

        let error = context(&directory, None, Environment::default())
            .vault()
            .unwrap_err();

        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn it_sends_no_key_to_a_new_instance_of_the_same_profile() {
        let directory = tempfile::tempdir().unwrap();
        let keychain = Keychain::in_memory();
        let scranton = InstanceUrl::parse("https://monica.dundermifflin.com").unwrap();
        keychain
            .store_key(&scranton, &SecretString::from("sk-canary-dunder-mifflin"))
            .unwrap();
        configure(&directory, "https://monica.sabre.example", None);

        let context =
            context(&directory, None, Environment::default()).with_keychain(keychain.clone());

        assert_eq!(
            context.client().err().map(|error| error.exit_code()),
            Some(3)
        );
        assert_eq!(
            keychain.key(&scranton).unwrap().unwrap().expose_secret(),
            "sk-canary-dunder-mifflin"
        );
    }

    #[test]
    fn it_uses_the_key_stored_for_the_instance_of_the_profile() {
        let directory = tempfile::tempdir().unwrap();
        let keychain = Keychain::in_memory();
        let scranton = InstanceUrl::parse("https://monica.dundermifflin.com").unwrap();
        keychain
            .store_key(&scranton, &SecretString::from("sk-canary-dunder-mifflin"))
            .unwrap();
        configure(&directory, "https://monica.dundermifflin.com", None);

        let context = context(&directory, None, Environment::default()).with_keychain(keychain);

        assert!(matches!(context.client(), Ok((_, _, KeySource::Keychain))));
    }
}
