// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The only place that writes: data to stdout, everything else to stderr.

mod json;
pub(crate) mod messages;
pub(crate) mod sanitize;
mod table;

use std::io::{self, BufWriter, IsTerminal, StdoutLock, Write};

use serde_json::Value;

use crate::cli::{Environment, GlobalOptions};

pub(crate) use json::without_lone_data;
pub(crate) use table::Column;

/// How the output is written, settled once from the options, the environment and the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent settings, each from its own flag"
)]
pub(crate) struct Mode {
    /// `--json`: data as JSON, no confirmation.
    pub(crate) json: bool,
    /// `--quiet`: no confirmation or notice.
    pub(crate) quiet: bool,
    /// `--verbose`: one diagnostic line per request.
    pub(crate) verbose: bool,
    /// Whether labels may be drawn in bold.
    pub(crate) color: bool,
    /// Whether stdout is a terminal.
    pub(crate) terminal: bool,
    /// Whether the CLI may ask a question.
    pub(crate) interactive: bool,
    /// The width tables must fit in.
    pub(crate) width: usize,
}

impl Mode {
    /// Reads the options, `NO_COLOR`, `COLUMNS` and the terminal state of the three standard streams.
    pub(crate) fn detect(global: &GlobalOptions, environment: &Environment) -> Self {
        let terminal = io::stdout().is_terminal();
        let interactive = !global.no_interaction
            && terminal
            && io::stdin().is_terminal()
            && io::stderr().is_terminal();

        Self {
            json: global.json,
            quiet: global.quiet,
            verbose: global.verbose,
            color: terminal && !global.no_color && !environment.no_color,
            terminal,
            interactive,
            width: environment
                .columns
                .filter(|columns| *columns > 0)
                .unwrap_or(80),
        }
    }
}

/// The buffered, locked stdout of the process.
pub(crate) struct Output {
    stdout: BufWriter<StdoutLock<'static>>,
    mode: Mode,
    array_items: Option<usize>,
}

impl std::fmt::Debug for Output {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Output")
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

impl Output {
    /// Locks stdout for the rest of the process.
    pub(crate) fn new(mode: Mode) -> Self {
        Self {
            stdout: BufWriter::new(io::stdout().lock()),
            mode,
            array_items: None,
        }
    }

    /// How this output is written.
    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// One JSON document, then a line break.
    pub(crate) fn document(&mut self, value: &Value) -> io::Result<()> {
        json::write(&mut self.stdout, value, self.mode.terminal)?;
        writeln!(self.stdout)
    }

    /// Opens the JSON array `--all --json` writes record by record.
    pub(crate) fn begin_array(&mut self) -> io::Result<()> {
        self.array_items = Some(0);
        write!(self.stdout, "[")
    }

    /// Adds one record to the open JSON array.
    pub(crate) fn array_item(&mut self, value: &Value) -> io::Result<()> {
        let written = self.array_items.unwrap_or_default();
        if written > 0 {
            write!(self.stdout, ",")?;
        }
        json::write(&mut self.stdout, value, self.mode.terminal)?;
        self.array_items = Some(written + 1);

        Ok(())
    }

    /// Closes the JSON array.
    pub(crate) fn end_array(&mut self) -> io::Result<()> {
        self.array_items = None;
        writeln!(self.stdout, "]")
    }

    /// Records as a table; `header` is false for the pages after the first.
    pub(crate) fn table(
        &mut self,
        records: &[Value],
        columns: &[Column],
        header: bool,
    ) -> io::Result<()> {
        if records.is_empty() {
            return Ok(());
        }

        writeln!(
            self.stdout,
            "{}",
            table::table(records, columns, self.mode.width, header)
        )
    }

    /// One record, one labelled value per line.
    pub(crate) fn record(&mut self, record: &Value, columns: &[Column]) -> io::Result<()> {
        writeln!(
            self.stdout,
            "{}",
            table::labelled(record, columns, self.mode.color)
        )
    }

    /// Sends what is buffered to stdout.
    pub(crate) fn flush(&mut self) -> io::Result<()> {
        self.stdout.flush()
    }

    /// A sentence saying what was done, on stderr, unless `--quiet` or `--json`.
    pub(crate) fn confirm(&self, message: &str) {
        if self.mode.quiet || self.mode.json {
            return;
        }

        diagnostic(message);
    }
}

/// One line on stderr, written whatever the mode.
pub(crate) fn diagnostic(message: &str) {
    let mut stderr = io::stderr().lock();
    let _ignored = writeln!(stderr, "{message}");
}
