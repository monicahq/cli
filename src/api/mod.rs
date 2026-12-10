// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Monica's JSON API: the HTTP client, its errors, and one module per resource.

mod client;
pub(crate) mod contacts;
pub(crate) mod keep_in_touch;
pub(crate) mod knowledge;
pub(crate) mod life_events;
pub(crate) mod me;
pub(crate) mod relationships;
pub(crate) mod reminders;
mod types;
pub(crate) mod vaults;

pub(crate) use client::{Client, LARGEST_PAGE, Paging, has_more_pages};
pub(crate) use types::{
    ContactId, FolderId, LifeEventId, LifeEventTypeId, NoteId, Patch, RelationshipId,
    RelationshipTypeId, ReminderId, SectionId, VaultId,
};

use serde_json::{Map, Value};

use crate::output::messages;
use crate::output::sanitize::{Lines, sanitize};

/// A request that did not succeed.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// 401: the key is unknown, revoked or expired.
    #[error("{}", messages::KEY_REFUSED)]
    Unauthenticated,
    /// 403: the key may not do this.
    #[error("{}", messages::PERMISSION_DENIED)]
    PermissionDenied,
    /// 404: nothing at that address, which includes a record of another account.
    #[error("{}", messages::NOT_FOUND)]
    NotFound,
    /// 422: the API refused what was sent, field by field.
    #[error("{}", validation_message(message, fields))]
    Validation {
        message: String,
        fields: Map<String, Value>,
    },
    /// 429: too many requests.
    #[error("{}", messages::RATE_LIMITED)]
    RateLimited,
    /// Another 4xx.
    #[error("{}", messages::request_refused(*status))]
    Refused { status: u16 },
    /// 5xx, named by the request identifier when the API gave one.
    #[error("{}", messages::server_failed(*status, request_id.as_deref()))]
    Server {
        status: u16,
        request_id: Option<String>,
    },
    /// 3xx, which is never followed.
    #[error("{}", messages::redirected(location))]
    Redirected { location: String },
    /// No answer: a timeout, a refused connection, a TLS failure.
    #[error("{}", messages::network_failed(reason))]
    Network { reason: String },
    /// An answer above the size cap.
    #[error("{}", messages::BODY_TOO_LARGE)]
    BodyTooLarge,
    /// An answer that is not JSON.
    #[error("{}", messages::UNREADABLE_ANSWER)]
    UnreadableAnswer,
}

impl Error {
    /// The exit code, as research R1 maps it.
    pub(crate) fn exit_code(&self) -> u8 {
        match self {
            Self::Refused { .. } | Self::UnreadableAnswer => 1,
            Self::Unauthenticated => 3,
            Self::PermissionDenied => 4,
            Self::NotFound => 5,
            Self::Validation { .. } => 6,
            Self::Server { .. }
            | Self::Redirected { .. }
            | Self::Network { .. }
            | Self::BodyTooLarge => 7,
            Self::RateLimited => 8,
        }
    }

    /// The fields the API refused, for the JSON error document.
    pub(crate) fn fields(&self) -> Option<&Map<String, Value>> {
        match self {
            Self::Validation { fields, .. } => Some(fields),
            Self::Unauthenticated
            | Self::PermissionDenied
            | Self::NotFound
            | Self::RateLimited
            | Self::Refused { .. }
            | Self::Server { .. }
            | Self::Redirected { .. }
            | Self::Network { .. }
            | Self::BodyTooLarge
            | Self::UnreadableAnswer => None,
        }
    }
}

/// The refusal of a 422, one line per field, every value from the API neutralised.
fn validation_message(message: &str, fields: &Map<String, Value>) -> String {
    let mut text = String::from(messages::VALIDATION_FAILED);
    if fields.is_empty() {
        text.push(' ');
        text.push_str(&sanitize(message, Lines::Single));
    }
    for (field, problems) in fields {
        let problems = problems.as_array().map_or_else(Vec::new, |problems| {
            problems.iter().filter_map(Value::as_str).collect()
        });
        for problem in problems {
            text.push_str("\n  ");
            text.push_str(&sanitize(field, Lines::Single));
            text.push_str(": ");
            text.push_str(&sanitize(problem, Lines::Single));
        }
    }

    text
}
