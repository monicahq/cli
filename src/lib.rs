// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Command line client for Monica, the personal relationship manager.

mod api;
mod cli;
mod commands;
mod config;
mod error;
mod output;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Arguments, Environment};
use crate::output::{Mode, Output, messages};

/// Parses the arguments, runs the command, and answers the exit code of the process.
pub fn run() -> ExitCode {
    std::panic::set_hook(Box::new(|information| {
        let location = information
            .location()
            .map(|location| format!(" ({}:{})", location.file(), location.line()))
            .unwrap_or_default();
        output::diagnostic(&format!("{}{location}", messages::UNEXPECTED_PANIC));
    }));

    let arguments = match Arguments::try_parse() {
        Ok(arguments) => arguments,
        Err(error) => {
            let _ignored = error.print();
            return ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2));
        }
    };
    let environment = Environment::read();
    let global = &arguments.global;
    let mode = Mode::detect(global, &environment);
    let mut output = Output::new(mode);

    let result =
        commands::run(arguments, environment, &mut output).and_then(|()| Ok(output.flush()?));
    let Err(error) = result else {
        return ExitCode::SUCCESS;
    };
    let error = match error {
        error::Error::Output(_) | error::Error::Interrupted => error,
        other => {
            let _ignored = output.flush();
            other
        }
    };

    report(&error, mode);

    ExitCode::from(error.exit_code())
}

fn report(error: &error::Error, mode: Mode) {
    if matches!(error, error::Error::Interrupted) {
        output::diagnostic("");
        return;
    }
    if error.is_silent() {
        return;
    }
    if mode.json {
        output::diagnostic(&error.document().to_string());
        return;
    }

    output::diagnostic(&error.to_string());
}
