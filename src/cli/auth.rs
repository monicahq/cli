// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica auth`.

use clap::{Args, Subcommand};

/// Sign in, sign out, and see who you are signed in as.
#[derive(Debug, Subcommand)]
pub(crate) enum AuthCommand {
    /// Sign in with an API key, stored in the keychain of this computer
    #[command(
        long_about = "Sign in with an API key, stored in the keychain of this computer.\n\n\
        Create a key in Monica, under Security, and name it after the CLI. The key is asked for \
        without being shown. Without a terminal, set MONICA_API_KEY and pass --url.\n\n\
        Example:\n  monica auth login --profile work --url https://monica.dundermifflin.com"
    )]
    Login(LoginArguments),
    /// Remove the key of the profile from this computer; it keeps working in Monica
    #[command(long_about = "Remove the key of the profile from this computer.\n\n\
        The key is not revoked: it keeps working in Monica, where you can revoke it.\n\n\
        Example:\n  monica auth logout --profile work")]
    Logout,
    /// Show the profile, the instance, the vault and who the key belongs to
    #[command(
        long_about = "Show the profile, the instance, the vault and who the key belongs to.\n\n\
        The key itself is never shown.\n\n\
        Example:\n  monica auth status"
    )]
    Status,
}

/// The options of `monica auth login`.
#[derive(Debug, Args)]
pub(crate) struct LoginArguments {
    /// The address of a self hosted instance; Monica Cloud when left out
    #[arg(long, value_name = "URL")]
    pub(crate) url: Option<String>,
}
