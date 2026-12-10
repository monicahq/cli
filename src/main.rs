// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `monica` command.

use std::process::ExitCode;

fn main() -> ExitCode {
    monica_cli::run()
}
