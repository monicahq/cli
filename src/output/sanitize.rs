// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Neutralises the characters of an API value that a terminal would act on.

use std::borrow::Cow;
use std::fmt::Write;

/// Whether a value keeps its line breaks and tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lines {
    /// One line: line breaks and tabs are escaped too.
    Single,
    /// Several lines, such as a note: line breaks and tabs are kept.
    Multiple,
}

/// Replaces control characters and bidirectional overrides by a visible escape such as `\u{1B}`.
pub(crate) fn sanitize(value: &str, lines: Lines) -> Cow<'_, str> {
    if !value.chars().any(|character| is_unsafe(character, lines)) {
        return Cow::Borrowed(value);
    }

    let mut safe = String::with_capacity(value.len() + 8);
    for character in value.chars() {
        if is_unsafe(character, lines) {
            let _infallible = write!(safe, "\\u{{{:X}}}", u32::from(character));
        } else {
            safe.push(character);
        }
    }

    Cow::Owned(safe)
}

/// Whether a terminal could act on the character: a C0 or C1 control or a bidirectional override.
pub(crate) fn is_unsafe(character: char, lines: Lines) -> bool {
    if lines == Lines::Multiple && matches!(character, '\n' | '\t') {
        return false;
    }

    character.is_control() || is_bidirectional_control(character)
}

/// Whether the character changes the direction of the text around it.
pub(crate) fn is_bidirectional_control(character: char) -> bool {
    matches!(character, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leaves_an_ordinary_name_untouched() {
        let name = "Dwight Schrute";

        let safe = sanitize(name, Lines::Single);

        assert!(matches!(safe, Cow::Borrowed("Dwight Schrute")));
    }

    #[test]
    fn it_escapes_a_sequence_that_would_retitle_the_terminal() {
        let name = "\u{1b}]0;Scranton\u{7}";

        let safe = sanitize(name, Lines::Single);

        assert_eq!(safe, "\\u{1B}]0;Scranton\\u{7}");
    }

    #[test]
    fn it_escapes_the_c1_controls() {
        let name = "Michael\u{9b}31m Scott";

        let safe = sanitize(name, Lines::Single);

        assert_eq!(safe, "Michael\\u{9B}31m Scott");
    }

    #[test]
    fn it_escapes_the_bidirectional_overrides() {
        let name = "Jim \u{202E}trebleH\u{2069}";

        let safe = sanitize(name, Lines::Single);

        assert_eq!(safe, "Jim \\u{202E}trebleH\\u{2069}");
    }

    #[test]
    fn it_escapes_a_line_break_in_a_single_line_value() {
        let name = "Pam\nBeesly";

        let safe = sanitize(name, Lines::Single);

        assert_eq!(safe, "Pam\\u{A}Beesly");
    }

    #[test]
    fn it_keeps_line_breaks_and_tabs_in_a_multiple_line_value() {
        let note = "## Dundies\n\tBest dressed\n";

        let safe = sanitize(note, Lines::Multiple);

        assert_eq!(safe, "## Dundies\n\tBest dressed\n");
    }

    #[test]
    fn it_still_escapes_a_carriage_return_in_a_multiple_line_value() {
        let note = "Stapler\rJello";

        let safe = sanitize(note, Lines::Multiple);

        assert_eq!(safe, "Stapler\\u{D}Jello");
    }
}
