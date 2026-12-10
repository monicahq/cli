// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Questions: the confirmation a destructive command needs, and what a failed question becomes.

use std::io;

use super::Error;
use crate::error;

/// Lets a destructive command go on: with `--yes`, or when the person answers yes on a terminal.
///
/// Without a terminal, or with `--no-interaction`, nothing is asked and the command ends with exit
/// code 2, so a script never deletes anything it did not say `--yes` to.
pub(crate) fn confirm(question: &str, yes: bool, interactive: bool) -> Result<(), error::Error> {
    if yes {
        return Ok(());
    }
    if !interactive {
        return Err(Error::NotConfirmed.into());
    }
    if ask(question)? {
        return Ok(());
    }

    Err(Error::Declined.into())
}

fn ask(question: &str) -> Result<bool, error::Error> {
    dialoguer::Confirm::new()
        .with_prompt(question)
        .default(false)
        .interact()
        .map_err(prompt_error)
}

/// A question that failed: Ctrl+C ends with 130, anything else with 1.
pub(crate) fn prompt_error(error: dialoguer::Error) -> error::Error {
    match error {
        dialoguer::Error::IO(error) if error.kind() == io::ErrorKind::Interrupted => {
            error::Error::Interrupted
        }
        dialoguer::Error::IO(_) => Error::Prompt.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_on_with_yes_without_asking() {
        assert!(confirm("Delete?", true, false).is_ok());
    }

    #[test]
    fn it_ends_with_2_without_yes_and_without_a_terminal() {
        let error = confirm("Delete?", false, false).err();

        assert_eq!(error.map(|error| error.exit_code()), Some(2));
    }

    #[test]
    fn it_ends_with_130_when_a_question_is_interrupted() {
        let interrupted = dialoguer::Error::IO(io::Error::from(io::ErrorKind::Interrupted));
        let broken = dialoguer::Error::IO(io::Error::from(io::ErrorKind::BrokenPipe));

        assert_eq!(prompt_error(interrupted).exit_code(), 130);
        assert_eq!(prompt_error(broken).exit_code(), 1);
    }
}
