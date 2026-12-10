// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica auth login`: check a key against `GET /me`, then keep it in the keychain.

use std::io;

use secrecy::SecretString;
use serde_json::Value;

use crate::api::{self, Client};
use crate::cli::{self, Context, LoginArguments};
use crate::commands::block_on;
use crate::config::{self, CLOUD_URL, InstanceUrl, Profile};
use crate::error::Error;
use crate::output::{Output, messages, without_lone_data};

/// Signs in: the instance, then the key, then `GET /me`; nothing is stored unless it answers 200.
pub(crate) fn run(
    arguments: &LoginArguments,
    mut context: Context,
    output: &mut Output,
) -> Result<(), Error> {
    let interactive = output.mode().interactive;
    let key_from_environment = context.environment.api_key.take();
    if key_from_environment.is_none() && !interactive {
        return Err(cli::Error::NoTerminalForLogin.into());
    }

    let instance = choose_instance(arguments, &context, interactive)?;
    let key = match key_from_environment {
        Some(key) => key,
        None => ask_key()?,
    };
    let user = block_on(sign_in(&mut context, &instance, &key))?;
    output.confirm(&messages::signed_in(
        &super::full_name(&user),
        &instance.origin(),
        &context.profile,
    ));

    Ok(())
}

/// Asks `GET /me` with the key, then stores the key and the profile; a refused key stores nothing.
async fn sign_in(
    context: &mut Context,
    instance: &InstanceUrl,
    key: &SecretString,
) -> Result<Value, Error> {
    let client = Client::new(instance, key, context.global.verbose)?;
    let user = without_lone_data(api::me::show(&client).await?);

    context.keychain()?.store_key(instance, key)?;
    record_profile(context, instance)?;

    Ok(user)
}

/// `--url`, then `MONICA_URL`, then the question, then the profile's instance, then Monica Cloud.
fn choose_instance(
    arguments: &LoginArguments,
    context: &Context,
    interactive: bool,
) -> Result<InstanceUrl, Error> {
    if let Some(url) = arguments.url.as_ref().or(context.environment.url.as_ref()) {
        return Ok(InstanceUrl::parse(url)?);
    }
    if interactive {
        return ask_instance();
    }
    let url = context
        .configuration
        .profiles
        .get(&context.profile)
        .map_or(CLOUD_URL, |profile| profile.url.as_str());

    Ok(InstanceUrl::parse(url)?)
}

fn ask_instance() -> Result<InstanceUrl, Error> {
    let choice = dialoguer::Select::new()
        .with_prompt(messages::PROMPT_CLOUD_OR_SELF_HOSTED)
        .items([messages::CHOICE_CLOUD, messages::CHOICE_SELF_HOSTED])
        .default(0)
        .interact()
        .map_err(prompt_error)?;
    if choice == 0 {
        return Ok(InstanceUrl::parse(CLOUD_URL)?);
    }

    let address: String = dialoguer::Input::new()
        .with_prompt(messages::PROMPT_URL)
        .validate_with(|address: &String| {
            InstanceUrl::parse(address)
                .map(|_| ())
                .map_err(|error| error.to_string())
        })
        .interact_text()
        .map_err(prompt_error)?;

    Ok(InstanceUrl::parse(&address)?)
}

fn ask_key() -> Result<SecretString, Error> {
    dialoguer::Password::new()
        .with_prompt(messages::PROMPT_KEY)
        .interact()
        .map(SecretString::from)
        .map_err(prompt_error)
}

fn prompt_error(error: dialoguer::Error) -> Error {
    match error {
        dialoguer::Error::IO(error) if error.kind() == io::ErrorKind::Interrupted => {
            Error::Interrupted
        }
        dialoguer::Error::IO(_) => cli::Error::Prompt.into(),
    }
}

/// Points the profile at the instance, keeping its vault when the instance did not change.
fn record_profile(context: &mut Context, instance: &InstanceUrl) -> Result<(), Error> {
    let origin = instance.origin();
    let vault = context
        .configuration
        .profiles
        .get(&context.profile)
        .filter(|profile| profile.url == origin)
        .and_then(|profile| profile.vault.clone());
    context
        .configuration
        .profiles
        .insert(context.profile.clone(), Profile { url: origin, vault });
    if context.configuration.active_profile.is_none() {
        context.configuration.active_profile = Some(context.profile.clone());
    }

    Ok(config::save(&context.directory, &context.configuration)?)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use secrecy::ExposeSecret;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::cli::{Environment, GlobalOptions};
    use crate::config::{Configuration, Keychain};

    const CANARY: &str = "sk-canary-dunder-mifflin";

    fn global() -> GlobalOptions {
        GlobalOptions {
            json: false,
            profile: Some("work".to_owned()),
            vault: None,
            no_interaction: true,
            quiet: true,
            verbose: false,
            no_color: true,
        }
    }

    fn context(directory: &tempfile::TempDir, keychain: &Keychain) -> Context {
        let environment = Environment {
            config_directory: Some(directory.path().to_path_buf()),
            ..Environment::default()
        };

        Context::load(global(), environment)
            .unwrap()
            .with_keychain(keychain.clone())
    }

    async fn monica(status: u16) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/me"))
            .respond_with(ResponseTemplate::new(status).set_body_json(json!({
                "data": {"type": "user", "id": "1", "attributes": {"first_name": "Michael", "last_name": "Scott"}}
            })))
            .mount(&server)
            .await;

        server
    }

    #[test]
    fn it_ends_with_130_when_a_question_is_interrupted() {
        let interrupted = dialoguer::Error::IO(io::Error::from(io::ErrorKind::Interrupted));
        let broken = dialoguer::Error::IO(io::Error::from(io::ErrorKind::BrokenPipe));

        assert_eq!(prompt_error(interrupted).exit_code(), 130);
        assert_eq!(prompt_error(broken).exit_code(), 1);
    }

    #[tokio::test]
    async fn it_stores_the_key_and_the_profile_once_monica_accepts_the_key() {
        let server = monica(200).await;
        let directory = tempfile::tempdir().unwrap();
        let keychain = Keychain::in_memory();
        let mut context = context(&directory, &keychain);
        let instance = InstanceUrl::parse(&server.uri()).unwrap();

        let user = sign_in(&mut context, &instance, &SecretString::from(CANARY))
            .await
            .unwrap();

        assert_eq!(super::super::full_name(&user), "Michael Scott");
        assert_eq!(
            keychain.key(&instance).unwrap().unwrap().expose_secret(),
            CANARY
        );
        let saved = config::load(directory.path()).unwrap();
        assert_eq!(saved.active_profile.as_deref(), Some("work"));
        assert_eq!(
            saved
                .profiles
                .get("work")
                .map(|profile| profile.url.clone()),
            Some(instance.origin())
        );
    }

    #[tokio::test]
    async fn it_stores_nothing_when_monica_refuses_the_key() {
        let server = monica(401).await;
        let directory = tempfile::tempdir().unwrap();
        let keychain = Keychain::in_memory();
        let mut context = context(&directory, &keychain);
        let instance = InstanceUrl::parse(&server.uri()).unwrap();

        let error = sign_in(&mut context, &instance, &SecretString::from(CANARY))
            .await
            .unwrap_err();

        assert_eq!(error.exit_code(), 3);
        assert!(keychain.key(&instance).unwrap().is_none());
        assert!(config::load(directory.path()).unwrap().profiles.is_empty());
    }

    #[tokio::test]
    async fn it_keeps_the_vault_of_a_profile_signed_in_again_on_the_same_instance() {
        let server = monica(200).await;
        let directory = tempfile::tempdir().unwrap();
        let keychain = Keychain::in_memory();
        let instance = InstanceUrl::parse(&server.uri()).unwrap();
        let mut configuration = Configuration::default();
        configuration.profiles.insert(
            "work".to_owned(),
            Profile {
                url: instance.origin(),
                vault: Some("dunder-mifflin".to_owned()),
            },
        );
        config::save(directory.path(), &configuration).unwrap();
        let mut context = context(&directory, &keychain);

        sign_in(&mut context, &instance, &SecretString::from(CANARY))
            .await
            .unwrap();

        let saved = config::load(directory.path()).unwrap();
        assert_eq!(
            saved
                .profiles
                .get("work")
                .and_then(|profile| profile.vault.clone())
                .as_deref(),
            Some("dunder-mifflin")
        );
    }
}
