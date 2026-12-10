// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `monica completions <shell>`: the completion script, built from the commands alone.

use clap::CommandFactory;

use crate::cli::{Arguments, Shell};
use crate::error::Error;
use crate::output::Output;

/// Writes the completion script of `shell` on stdout. It reads no configuration, no keychain and
/// no network, so it completes commands and flags, never values from Monica.
pub(crate) fn run(shell: Shell, output: &mut Output) -> Result<(), Error> {
    let mut script = Vec::new();
    clap_complete::generate(
        shell.generator(),
        &mut Arguments::command(),
        "monica",
        &mut script,
    );

    Ok(output.script(&script)?)
}
