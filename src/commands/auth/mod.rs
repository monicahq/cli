// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica auth login`, `logout` and `status`.

mod login;
mod logout;
mod status;

use serde_json::Value;

use crate::cli::{AuthCommand, Context};
use crate::error::Error;
use crate::output::Output;
use crate::output::sanitize::{Lines, sanitize};

/// Runs one `monica auth` command.
pub(crate) fn run(
    command: AuthCommand,
    context: Context,
    output: &mut Output,
) -> Result<(), Error> {
    match command {
        AuthCommand::Login(arguments) => login::run(&arguments, context, output),
        AuthCommand::Logout => logout::run(&context, output),
        AuthCommand::Status => status::run(&context, output),
    }
}

/// The first and last name of the user `GET /me` answered with, neutralised.
fn full_name(user: &Value) -> String {
    let part = |name: &str| {
        user.pointer(&format!("/attributes/{name}"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let name = format!("{} {}", part("first_name"), part("last_name"));

    sanitize(name.trim(), Lines::Single).into_owned()
}
