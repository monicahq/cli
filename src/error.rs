// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every failure a command can end with, and the exit code of each.

use std::io;

use serde_json::{Value, json};

use crate::output::messages;
use crate::{api, cli, config};

/// A command that did not succeed.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// A request to the API failed.
    #[error(transparent)]
    Api(#[from] api::Error),
    /// The configuration or the keychain failed.
    #[error(transparent)]
    Config(#[from] config::Error),
    /// The command cannot run as asked.
    #[error(transparent)]
    Cli(#[from] cli::Error),
    /// Writing to stdout failed, which includes a closed pipe.
    #[error("{}", messages::output_failed(&.0.to_string()))]
    Output(#[from] io::Error),
    /// The asynchronous runtime could not start.
    #[error("{}", messages::RUNTIME_FAILED)]
    Runtime(io::Error),
    /// Ctrl+C.
    #[error("")]
    Interrupted,
}

impl Error {
    /// The exit code of the failure, as constitution principle V fixes them.
    pub(crate) fn exit_code(&self) -> u8 {
        match self {
            Self::Api(error) => error.exit_code(),
            Self::Config(error) => error.exit_code(),
            Self::Cli(error) => error.exit_code(),
            Self::Output(error) if error.kind() == io::ErrorKind::BrokenPipe => 0,
            Self::Output(_) | Self::Runtime(_) => 1,
            Self::Interrupted => 130,
        }
    }

    /// Whether the failure is reported at all: a closed pipe and Ctrl+C are not.
    pub(crate) fn is_silent(&self) -> bool {
        match self {
            Self::Output(error) => error.kind() == io::ErrorKind::BrokenPipe,
            Self::Interrupted => true,
            Self::Api(_) | Self::Config(_) | Self::Cli(_) | Self::Runtime(_) => false,
        }
    }

    /// The error document `--json` writes on stderr.
    pub(crate) fn document(&self) -> Value {
        let fields = match self {
            Self::Api(error) => error.fields().cloned().map(Value::Object),
            Self::Config(_)
            | Self::Cli(_)
            | Self::Output(_)
            | Self::Runtime(_)
            | Self::Interrupted => None,
        };

        json!({
            "error": {
                "code": self.exit_code(),
                "message": self.to_string(),
                "fields": fields.unwrap_or(Value::Null),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_ends_quietly_with_success_on_a_closed_pipe() {
        let error = Error::Output(io::Error::from(io::ErrorKind::BrokenPipe));

        assert_eq!(error.exit_code(), 0);
        assert!(error.is_silent());
    }

    #[test]
    fn it_reports_any_other_failure_to_write_the_output() {
        let error = Error::Output(io::Error::from(io::ErrorKind::StorageFull));

        assert_eq!(error.exit_code(), 1);
        assert!(!error.is_silent());
    }

    #[test]
    fn it_ends_with_130_on_ctrl_c() {
        assert_eq!(Error::Interrupted.exit_code(), 130);
    }

    #[test]
    fn it_names_the_exit_code_and_the_refused_fields_in_the_json_document() {
        let mut fields = serde_json::Map::new();
        fields.insert("name".to_owned(), json!(["The name field is required."]));
        let error = Error::Api(api::Error::Validation {
            message: String::new(),
            fields,
        });

        let document = error.document();

        assert_eq!(document.pointer("/error/code"), Some(&json!(6)));
        assert_eq!(
            document.pointer("/error/fields/name/0"),
            Some(&json!("The name field is required."))
        );
    }
}
