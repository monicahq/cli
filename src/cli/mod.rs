// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The arguments the `monica` command accepts.

use clap::Parser;

/// The arguments of the `monica` command.
#[derive(Debug, Parser)]
#[command(
    name = "monica",
    version,
    about = "Command line client for Monica, the personal relationship manager",
    arg_required_else_help = true
)]
pub struct Arguments {}
