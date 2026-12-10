// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Records as a table, or one labelled value per line when the table is wider than the terminal.

use comfy_table::Table;
use serde_json::Value;

use super::messages;
use super::sanitize::{Lines, sanitize};

/// One column of a table, or one line of a record: its label and where its value is in the record.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Column {
    /// The label shown to the reader.
    pub(crate) label: &'static str,
    /// The JSON pointer of the value, such as `/attributes/name`.
    pub(crate) pointer: &'static str,
}

/// The text of one value, neutralised for the terminal.
pub(crate) fn cell(record: &Value, pointer: &str) -> String {
    match record.pointer(pointer) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => sanitize(text, Lines::Single).into_owned(),
        Some(Value::Bool(true)) => messages::YES.to_owned(),
        Some(Value::Bool(false)) => messages::NO.to_owned(),
        Some(Value::Number(number)) => number.to_string(),
        Some(value @ (Value::Array(_) | Value::Object(_))) => {
            sanitize(&value.to_string(), Lines::Single).into_owned()
        }
    }
}

/// The records as a table without borders, or as labelled blocks when the table is wider than `width`.
pub(crate) fn table(records: &[Value], columns: &[Column], width: usize, header: bool) -> String {
    let mut table = Table::new();
    table.load_style(comfy_table::presets::NOTHING);
    if header {
        table.set_header(columns.iter().map(|column| column.label));
    }
    for record in records {
        table.add_row(columns.iter().map(|column| cell(record, column.pointer)));
    }
    for column in table.column_iter_mut() {
        column.set_padding((0, 2));
    }

    let lines: Vec<String> = table
        .lines()
        .map(|line| line.trim_end().to_owned())
        .collect();
    if lines.iter().any(|line| line.chars().count() > width) {
        return records
            .iter()
            .map(|record| labelled(record, columns, false))
            .collect::<Vec<_>>()
            .join("\n\n");
    }

    lines.join("\n")
}

/// One labelled value per line; labels in bold when `bold` is set.
pub(crate) fn labelled(record: &Value, columns: &[Column], bold: bool) -> String {
    let label_width = columns
        .iter()
        .map(|column| column.label.chars().count())
        .max()
        .unwrap_or_default();

    columns
        .iter()
        .map(|column| {
            let label = format!("{:<label_width$}", column.label);
            let label = if bold {
                format!("\u{1b}[1m{label}\u{1b}[0m")
            } else {
                label
            };
            format!("{label}  {}", cell(record, column.pointer))
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const COLUMNS: [Column; 3] = [
        Column {
            label: "Name",
            pointer: "/attributes/name",
        },
        Column {
            label: "Contacts",
            pointer: "/attributes/contact_count",
        },
        Column {
            label: "Default",
            pointer: "/attributes/is_default",
        },
    ];

    fn vaults() -> Vec<Value> {
        vec![
            json!({"attributes": {"name": "Dunder Mifflin", "contact_count": 12, "is_default": true}}),
            json!({"attributes": {"name": "Schrute Farms", "contact_count": 3, "is_default": false}}),
        ]
    }

    #[test]
    fn it_draws_a_table_when_it_fits() {
        insta::assert_snapshot!(table(&vaults(), &COLUMNS, 80, true));
    }

    #[test]
    fn it_draws_a_table_exactly_as_wide_as_the_terminal() {
        let drawn = table(&vaults(), &COLUMNS, 33, true);

        assert!(drawn.starts_with("Name            Contacts  Default"));
    }

    #[test]
    fn it_leaves_out_the_header_of_a_following_page() {
        insta::assert_snapshot!(table(&vaults(), &COLUMNS, 80, false));
    }

    #[test]
    fn it_falls_back_to_one_value_per_line_when_the_table_is_too_wide() {
        insta::assert_snapshot!(table(&vaults(), &COLUMNS, 20, true));
    }

    #[test]
    fn it_neutralises_an_escape_sequence_in_a_value() {
        let records = vec![json!({"attributes": {"name": "\u{1b}]0;Scranton\u{7}"}})];

        insta::assert_snapshot!(table(&records, &COLUMNS, 80, true));
    }

    #[test]
    fn it_prints_a_record_one_labelled_value_per_line() {
        let record = json!({"attributes": {"name": "Dunder Mifflin", "contact_count": 12}});

        insta::assert_snapshot!(labelled(&record, &COLUMNS, false));
    }
}
