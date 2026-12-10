// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `monica` command.

use std::process::ExitCode;

use clap::Parser;
use monica_cli::cli::Arguments;

fn main() -> ExitCode {
    Arguments::parse();

    ExitCode::SUCCESS
}
