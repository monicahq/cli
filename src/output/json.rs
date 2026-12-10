// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! JSON written as the API sent it, made safe for a terminal when it goes to one.

use std::io::{self, Write};

use serde::Serialize;
use serde_json::Value;
use serde_json::ser::{Formatter, Serializer};

use super::sanitize::is_bidirectional_control;

/// The record inside a lone `data` wrapper, or the body unchanged.
pub(crate) fn without_lone_data(body: Value) -> Value {
    match body {
        Value::Object(mut object) if object.len() == 1 && object.contains_key("data") => {
            object.remove("data").unwrap_or(Value::Null)
        }
        other => other,
    }
}

/// Writes the value compactly; for a terminal, escapes the controls serde leaves raw.
pub(crate) fn write<W: Write + ?Sized>(
    writer: &mut W,
    value: &Value,
    terminal: bool,
) -> io::Result<()> {
    if terminal {
        let mut serializer = Serializer::with_formatter(&mut *writer, TerminalSafe);
        value.serialize(&mut serializer)?;
    } else {
        serde_json::to_writer(&mut *writer, value)?;
    }

    Ok(())
}

/// `serde_json` already escapes C0 controls; this adds DEL, the C1 controls and the bidirectional overrides.
struct TerminalSafe;

impl Formatter for TerminalSafe {
    fn write_string_fragment<W: Write + ?Sized>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        let mut start = 0;
        for (index, character) in fragment.char_indices() {
            if matches!(character, '\u{7F}'..='\u{9F}') || is_bidirectional_control(character) {
                writer.write_all(fragment.get(start..index).unwrap_or_default().as_bytes())?;
                write!(writer, "\\u{:04X}", u32::from(character))?;
                start = index + character.len_utf8();
            }
        }

        writer.write_all(fragment.get(start..).unwrap_or_default().as_bytes())
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use serde_json::json;

    use super::*;

    fn written(value: &Value, terminal: bool) -> String {
        let mut buffer = Vec::new();
        write(&mut buffer, value, terminal).unwrap();

        String::from_utf8(buffer).unwrap()
    }

    #[test]
    fn it_removes_a_lone_data_wrapper() {
        let body = json!({"data": {"id": "1", "type": "vault"}});

        assert_eq!(without_lone_data(body), json!({"id": "1", "type": "vault"}));
    }

    #[test]
    fn it_keeps_a_list_with_its_meta() {
        let body = json!({"data": [], "meta": {"total": 0}});

        assert_eq!(without_lone_data(body.clone()), body);
    }

    #[test]
    fn it_keeps_the_order_of_the_keys_the_api_sent() {
        let body: Value =
            serde_json::from_str(r#"{"type":"vault","id":"1","attributes":{"name":"Sales"}}"#)
                .unwrap();

        assert_eq!(
            written(&body, false),
            r#"{"type":"vault","id":"1","attributes":{"name":"Sales"}}"#
        );
    }

    #[test]
    fn it_escapes_c1_controls_and_overrides_for_a_terminal_only() {
        let body = json!({"name": "Jim\u{9b}\u{202e}Halpert"});

        assert_eq!(written(&body, true), r#"{"name":"Jim\u009B\u202EHalpert"}"#);
        assert_eq!(
            written(&body, false),
            "{\"name\":\"Jim\u{9b}\u{202e}Halpert\"}"
        );
    }

    #[test]
    fn it_writes_valid_json_for_a_terminal() {
        let body = json!({"name": "\u{1b}]0;Scranton\u{7}\u{9b}"});

        let parsed: Value = serde_json::from_str(&written(&body, true)).unwrap();

        assert_eq!(parsed, body);
    }
}
