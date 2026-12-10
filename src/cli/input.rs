// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a command reads from a file or from stdin: an `--input` JSON document sent as the body of
//! a request, or the text of a note. Both are kept exactly as read.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde_json::{Map, Value};

use super::Error;

/// The largest document read, the same cap as an answer from Monica.
const INPUT_LIMIT: u64 = 32 * 1024 * 1024;

/// Reads the document from the file named, or from stdin for `-`, and checks it is a JSON object.
///
/// The bytes are returned as read, so a key set to `null` reaches Monica as `null` and an absent
/// key stays absent.
pub(crate) fn read(source: &Path) -> Result<Vec<u8>, Error> {
    let (reader, name) = open(source)?;

    read_from(reader, &name)
}

/// Reads UTF-8 text from the file named, or from stdin for `-`, without changing a byte of it.
pub(crate) fn text(source: &Path) -> Result<String, Error> {
    let (reader, name) = open(source)?;

    text_from(reader, &name)
}

fn open(source: &Path) -> Result<(Box<dyn Read>, String), Error> {
    let name = source.display().to_string();
    if source == Path::new("-") {
        return Ok((Box::new(io::stdin().lock()), name));
    }
    let file = File::open(source).map_err(|error| Error::InputUnreadable {
        name: name.clone(),
        reason: error.to_string(),
    })?;

    Ok((Box::new(file), name))
}

fn read_from(reader: impl Read, name: &str) -> Result<Vec<u8>, Error> {
    let document = bytes(reader, name)?;
    if serde_json::from_slice::<Map<String, Value>>(&document).is_err() {
        return Err(Error::InputNotAnObject {
            name: name.to_owned(),
        });
    }

    Ok(document)
}

fn text_from(reader: impl Read, name: &str) -> Result<String, Error> {
    String::from_utf8(bytes(reader, name)?).map_err(|_| Error::InputNotText {
        name: name.to_owned(),
    })
}

fn bytes(reader: impl Read, name: &str) -> Result<Vec<u8>, Error> {
    let mut read = Vec::new();
    reader
        .take(INPUT_LIMIT + 1)
        .read_to_end(&mut read)
        .map_err(|error| Error::InputUnreadable {
            name: name.to_owned(),
            reason: error.to_string(),
        })?;
    if read.len() as u64 > INPUT_LIMIT {
        return Err(Error::InputTooLarge {
            name: name.to_owned(),
        });
    }

    Ok(read)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn it_keeps_the_document_byte_for_byte() {
        let document = b"{ \"nickname\" : null,\n  \"first_name\": \"Pam\" }\n";

        let read = read_from(&document[..], "pam.json").unwrap();

        assert_eq!(read, document);
    }

    #[test]
    fn it_refuses_a_document_that_is_not_a_json_object() {
        let refused = ["[1, 2]", "\"Pam\"", "{\"first_name\": ", ""]
            .map(|document| read_from(document.as_bytes(), "pam.json").err());

        for error in refused {
            assert!(matches!(error, Some(Error::InputNotAnObject { .. })));
        }
    }

    #[test]
    fn it_reads_at_most_32_mebibytes() {
        assert_eq!(INPUT_LIMIT, 33_554_432);
    }

    #[test]
    fn it_refuses_a_document_larger_than_32_mebibytes() {
        let size = usize::try_from(INPUT_LIMIT).unwrap() + 1;
        let document = vec![b' '; size];

        let error = read_from(document.as_slice(), "large.json").err();

        assert!(matches!(error, Some(Error::InputTooLarge { .. })));
    }

    #[test]
    fn it_reads_a_document_of_exactly_32_mebibytes() {
        let size = usize::try_from(INPUT_LIMIT).unwrap();
        let mut document = b"{".to_vec();
        document.resize(size - 1, b' ');
        document.push(b'}');

        let read = read_from(document.as_slice(), "large.json").unwrap();

        assert_eq!(read.len(), size);
    }

    #[test]
    fn it_keeps_text_byte_for_byte() {
        let note = "---\ntitle: Dundies\n---\n| Award | Winner |\n| --- | --- |\n| Best dressed | Pam |  \n\nÉté, naïveté 🏆  \n";

        let read = text_from(note.as_bytes(), "dundies.md").unwrap();

        assert_eq!(read, note);
    }

    #[test]
    fn it_refuses_text_that_is_not_utf_8() {
        let error = text_from(&b"Scranton \xff"[..], "dundies.md").err();

        assert!(matches!(error, Some(Error::InputNotText { name }) if name == "dundies.md"));
    }

    #[test]
    fn it_reads_the_text_of_the_file_named() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"## Best dressed\n").unwrap();

        let read = text(file.path()).unwrap();

        assert_eq!(read, "## Best dressed\n");
    }

    #[test]
    fn it_reads_the_file_named() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"{\"nickname\": \"Pammy\"}").unwrap();

        let read = read(file.path()).unwrap();

        assert_eq!(read, b"{\"nickname\": \"Pammy\"}");
    }

    #[test]
    fn it_names_the_file_it_cannot_open() {
        let error = read(Path::new("/nonexistent/dunder-mifflin.json")).err();

        assert!(matches!(
            error,
            Some(Error::InputUnreadable { name, .. }) if name == "/nonexistent/dunder-mifflin.json"
        ));
    }
}
