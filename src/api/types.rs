// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The identifiers the API addresses records by, one type each so they cannot be swapped, and the
//! three states of a field an update sends.

use serde::{Deserialize, Serialize, Serializer};

macro_rules! identifier {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(transparent)]
        pub(crate) struct $name(String);

        impl $name {
            /// Wraps an identifier given on the command line, in the environment or in the profile.
            pub(crate) fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            /// The identifier, as it goes into a path.
            pub(crate) fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

identifier!(
    /// A vault, by its id or its slug.
    VaultId
);
identifier!(
    /// A contact, by its id or its slug.
    ContactId
);
identifier!(
    /// A relationship between two contacts.
    RelationshipId
);
identifier!(
    /// A section of the template a contact follows.
    SectionId
);

identifier!(
    /// A folder of knowledge notes and lists.
    FolderId
);
identifier!(
    /// A knowledge note.
    NoteId
);
identifier!(
    /// A life event.
    LifeEventId
);
identifier!(
    /// A life event type of the account.
    LifeEventTypeId
);
identifier!(
    /// A reminder.
    ReminderId
);

/// A relationship type of the account. It only travels in request bodies, never in a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct RelationshipTypeId(String);

impl RelationshipTypeId {
    /// Wraps the identifier given on the command line.
    pub(crate) fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// A field of an update: left as it is, cleared, or given a value.
///
/// An unchanged field is left out of the request with
/// `#[serde(skip_serializing_if = "Patch::is_unchanged")]`; a cleared one is sent as `null`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Patch<T> {
    /// Not sent: Monica keeps the value it holds.
    #[default]
    Unchanged,
    /// Sent as `null`: Monica clears the value.
    Clear,
    /// Sent as the value.
    Set(T),
}

impl<T> Patch<T> {
    /// The patch for a field given as a value, as a request to clear it, or not at all.
    pub(crate) fn from_options(value: Option<T>, clear: bool) -> Self {
        match (value, clear) {
            (Some(value), _) => Self::Set(value),
            (None, true) => Self::Clear,
            (None, false) => Self::Unchanged,
        }
    }

    /// Whether the field is left out of the request.
    pub(crate) fn is_unchanged(&self) -> bool {
        matches!(self, Self::Unchanged)
    }
}

impl<T: Serialize> Serialize for Patch<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Set(value) => value.serialize(serializer),
            Self::Unchanged | Self::Clear => serializer.serialize_none(),
        }
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "test")]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Serialize)]
    struct Change {
        #[serde(skip_serializing_if = "Patch::is_unchanged")]
        nickname: Patch<String>,
        #[serde(skip_serializing_if = "Patch::is_unchanged")]
        last_name: Patch<String>,
        #[serde(skip_serializing_if = "Patch::is_unchanged")]
        first_name: Patch<String>,
    }

    #[test]
    fn it_sends_a_value_sends_null_to_clear_and_leaves_out_what_is_unchanged() {
        let change = Change {
            nickname: Patch::from_options(Some("Pammy".to_owned()), false),
            last_name: Patch::from_options(None, true),
            first_name: Patch::from_options(None, false),
        };

        let sent = serde_json::to_value(&change).unwrap();

        assert_eq!(sent, json!({"nickname": "Pammy", "last_name": null}));
    }

    #[test]
    fn it_keeps_the_identifier_as_given() {
        let contact = ContactId::new("pam-beesly");

        assert_eq!(contact.as_str(), "pam-beesly");
        assert_eq!(serde_json::to_value(&contact).unwrap(), json!("pam-beesly"));
    }
}
