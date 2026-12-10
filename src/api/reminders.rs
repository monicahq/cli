// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reminders: those of a vault, their coming dates, and those of a contact.

use serde::Serialize;
use serde_json::Value;

use super::{Client, ContactId, Error, Patch, ReminderId, VaultId};

/// The body of `POST` and `PUT .../contacts/{contact}/reminders`: what is not given is not sent.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Reminder {
    /// `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    /// `starts_on`, as `YYYY-MM-DD`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) starts_on: Patch<String>,
    /// `cadence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cadence: Option<String>,
    /// `interval`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) interval: Patch<u32>,
    /// `time`, as `HH:MM`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) time: Option<String>,
    /// `timezone`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) timezone: Patch<String>,
}

impl Reminder {
    /// Whether the change sends no field at all.
    pub(crate) fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.starts_on.is_unchanged()
            && self.cadence.is_none()
            && self.interval.is_unchanged()
            && self.time.is_none()
            && self.timezone.is_unchanged()
    }
}

/// `GET /vaults/{vault}/reminders`: one page of the reminders the query narrows.
pub(crate) async fn list(
    client: &Client,
    vault: &VaultId,
    query: &[(&str, &str)],
    page: u32,
    limit: Option<u32>,
) -> Result<Value, Error> {
    client
        .page(&["vaults", vault.as_str(), "reminders"], query, page, limit)
        .await
}

/// `GET /vaults/{vault}/reminder-occurrences`: one page of reminder dates, as Monica sorts them.
pub(crate) async fn occurrences(
    client: &Client,
    vault: &VaultId,
    query: &[(&str, &str)],
    page: u32,
    limit: Option<u32>,
) -> Result<Value, Error> {
    client
        .page(
            &["vaults", vault.as_str(), "reminder-occurrences"],
            query,
            page,
            limit,
        )
        .await
}

/// `POST /vaults/{vault}/contacts/{contact}/reminders`.
pub(crate) async fn create(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .post(
            &[
                "vaults",
                vault.as_str(),
                "contacts",
                contact.as_str(),
                "reminders",
            ],
            body,
        )
        .await
}

/// `PUT /vaults/{vault}/contacts/{contact}/reminders/{reminder}`.
pub(crate) async fn update(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
    reminder: &ReminderId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .put(
            &[
                "vaults",
                vault.as_str(),
                "contacts",
                contact.as_str(),
                "reminders",
                reminder.as_str(),
            ],
            body,
        )
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(change: impl FnOnce(&mut Reminder)) -> Reminder {
        let mut reminder = Reminder::default();
        change(&mut reminder);
        reminder
    }

    #[test]
    fn it_is_empty_when_no_field_is_given() {
        assert!(Reminder::default().is_empty());
    }

    #[test]
    fn it_is_not_empty_when_any_one_field_is_given() {
        let changes = [
            with(|reminder| reminder.name = Some("Call Pam".to_owned())),
            with(|reminder| reminder.starts_on = Patch::Clear),
            with(|reminder| reminder.cadence = Some("yearly".to_owned())),
            with(|reminder| reminder.interval = Patch::Clear),
            with(|reminder| reminder.time = Some("10:00".to_owned())),
            with(|reminder| reminder.timezone = Patch::Clear),
        ];

        for change in changes {
            assert!(!change.is_empty(), "{change:?} counts as empty");
        }
    }
}
