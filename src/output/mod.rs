// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The only place that writes: data to stdout, everything else to stderr.

mod json;
pub(crate) mod messages;
pub(crate) mod sanitize;
mod table;

use std::borrow::Cow;
use std::io::{self, BufWriter, IsTerminal, StdoutLock, Write};

use serde_json::Value;

use crate::cli::{Environment, GlobalOptions};
use sanitize::{Lines, sanitize};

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
        let terminals = Terminals {
            stdin: io::stdin().is_terminal(),
            stdout: io::stdout().is_terminal(),
            stderr: io::stderr().is_terminal(),
        };

        Self::new(global, environment, terminals)
    }

    /// Settles the mode for the given terminal state.
    fn new(global: &GlobalOptions, environment: &Environment, terminals: Terminals) -> Self {
        let terminal = terminals.stdout;
        let interactive =
            !global.no_interaction && terminals.stdin && terminals.stdout && terminals.stderr;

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

/// Which standard streams are a terminal.
#[derive(Debug, Clone, Copy)]
struct Terminals {
    stdin: bool,
    stdout: bool,
    stderr: bool,
}

/// The buffered, locked stdout of the process.
pub(crate) struct Output {
    stdout: BufWriter<StdoutLock<'static>>,
    mode: Mode,
    array_items: Option<usize>,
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

    /// Text that is the data itself, such as a note: written as it is to a pipe or a file, so it
    /// can be read back byte for byte, and made safe to show on a terminal.
    pub(crate) fn text(&mut self, text: &str) -> io::Result<()> {
        if self.mode.terminal {
            return self.stdout.write_all(on_terminal(text).as_bytes());
        }

        self.stdout.write_all(text.as_bytes())
    }

    /// Writes bytes the CLI generated itself, such as a completion script, unchanged. Never data
    /// from Monica, which goes through [`Self::text`] or a table.
    pub(crate) fn script(&mut self, script: &[u8]) -> io::Result<()> {
        self.stdout.write_all(script)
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

/// Text shown on a terminal: escape sequences neutralised, and ending with a line break so the
/// prompt starts on a line of its own.
fn on_terminal(text: &str) -> Cow<'_, str> {
    let safe = sanitize(text, Lines::Multiple);
    if safe.is_empty() || safe.ends_with('\n') {
        return safe;
    }

    Cow::Owned(format!("{safe}\n"))
}

/// One line on stderr, written whatever the mode.
pub(crate) fn diagnostic(message: &str) {
    let mut stderr = io::stderr().lock();
    let _ignored = writeln!(stderr, "{message}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_TERMINAL: Terminals = Terminals {
        stdin: true,
        stdout: true,
        stderr: true,
    };

    fn global() -> GlobalOptions {
        GlobalOptions {
            json: false,
            profile: None,
            vault: None,
            no_interaction: false,
            quiet: false,
            verbose: false,
            no_color: false,
        }
    }

    #[test]
    fn it_neutralises_escape_sequences_and_keeps_the_lines_of_a_text_on_a_terminal() {
        let shown = on_terminal("## Best dressed\n\u{1b}]0;Scranton\u{7}Pam");

        assert!(!shown.contains('\u{1b}'));
        assert!(shown.starts_with("## Best dressed\n"));
        assert!(shown.ends_with("Pam\n"));
    }

    #[test]
    fn it_adds_no_line_break_to_a_text_that_ends_with_one_or_is_empty() {
        assert_eq!(on_terminal("Pam\n"), "Pam\n");
        assert_eq!(on_terminal(""), "");
    }

    #[test]
    fn it_asks_questions_only_when_the_three_streams_are_a_terminal() {
        let environment = Environment::default();
        let piped_in = Terminals {
            stdin: false,
            ..EVERY_TERMINAL
        };
        let piped_out = Terminals {
            stdout: false,
            ..EVERY_TERMINAL
        };
        let piped_err = Terminals {
            stderr: false,
            ..EVERY_TERMINAL
        };

        assert!(Mode::new(&global(), &environment, EVERY_TERMINAL).interactive);
        assert!(!Mode::new(&global(), &environment, piped_in).interactive);
        assert!(!Mode::new(&global(), &environment, piped_out).interactive);
        assert!(!Mode::new(&global(), &environment, piped_err).interactive);
    }

    #[test]
    fn it_never_asks_with_no_interaction() {
        let options = GlobalOptions {
            no_interaction: true,
            ..global()
        };

        assert!(!Mode::new(&options, &Environment::default(), EVERY_TERMINAL).interactive);
    }

    #[test]
    fn it_draws_bold_only_on_a_terminal_without_no_color() {
        let environment = Environment::default();
        let no_color_variable = Environment {
            no_color: true,
            ..Environment::default()
        };
        let no_color_option = GlobalOptions {
            no_color: true,
            ..global()
        };
        let piped_out = Terminals {
            stdout: false,
            ..EVERY_TERMINAL
        };

        assert!(Mode::new(&global(), &environment, EVERY_TERMINAL).color);
        assert!(!Mode::new(&global(), &environment, piped_out).color);
        assert!(!Mode::new(&global(), &no_color_variable, EVERY_TERMINAL).color);
        assert!(!Mode::new(&no_color_option, &environment, EVERY_TERMINAL).color);
    }

    #[test]
    fn it_fits_tables_in_columns_or_80() {
        let narrow = Environment {
            columns: Some(40),
            ..Environment::default()
        };
        let zero = Environment {
            columns: Some(0),
            ..Environment::default()
        };

        assert_eq!(Mode::new(&global(), &narrow, EVERY_TERMINAL).width, 40);
        assert_eq!(Mode::new(&global(), &zero, EVERY_TERMINAL).width, 80);
        assert_eq!(
            Mode::new(&global(), &Environment::default(), EVERY_TERMINAL).width,
            80
        );
    }
}
