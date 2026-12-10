// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Life events of a vault, and the life event types of the account with their fields.

use serde::Serialize;
use serde_json::Value;

use super::{Client, ContactId, Error, LifeEventId, LifeEventTypeId, Patch, VaultId};

/// The body of `POST .../life-events` and `PUT .../life-events/{id}`: what is not given is not sent.
#[derive(Debug, Default, Serialize)]
pub(crate) struct LifeEventFields {
    /// `life_event_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) life_event_type: Option<LifeEventTypeId>,
    /// `happened_on`, as `YYYY-MM-DD`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) happened_on: Option<String>,
    /// `participants`, the first being the contact the event is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) participants: Option<Vec<ContactId>>,
    /// `title`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) title: Patch<String>,
    /// `narrative`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) narrative: Patch<String>,
    /// `location`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) location: Patch<String>,
    /// `duration_in_minutes`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) duration_in_minutes: Patch<u32>,
    /// `user_was_there`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) user_was_there: Option<bool>,
}

impl LifeEventFields {
    /// Whether the change sends no field at all.
    pub(crate) fn is_empty(&self) -> bool {
        self.life_event_type.is_none()
            && self.happened_on.is_none()
            && self.participants.is_none()
            && self.title.is_unchanged()
            && self.narrative.is_unchanged()
            && self.location.is_unchanged()
            && self.duration_in_minutes.is_unchanged()
            && self.user_was_there.is_none()
    }
}

/// `GET /life-event-types`: one page of the life event types.
pub(crate) async fn types(client: &Client, page: u32, limit: Option<u32>) -> Result<Value, Error> {
    client.page(&["life-event-types"], &[], page, limit).await
}

/// `GET /life-event-types/{type}/fields`: the sections and fields a type asks for.
pub(crate) async fn type_fields(client: &Client, kind: &LifeEventTypeId) -> Result<Value, Error> {
    client
        .get(&["life-event-types", kind.as_str(), "fields"], &[])
        .await
}

/// `GET /vaults/{vault}/life-events`: one page of the life events the query narrows.
pub(crate) async fn list(
    client: &Client,
    vault: &VaultId,
    query: &[(&str, &str)],
    page: u32,
    limit: Option<u32>,
) -> Result<Value, Error> {
    client
        .page(
            &["vaults", vault.as_str(), "life-events"],
            query,
            page,
            limit,
        )
        .await
}

/// `GET /vaults/{vault}/life-events/{life_event}`.
pub(crate) async fn show(
    client: &Client,
    vault: &VaultId,
    event: &LifeEventId,
) -> Result<Value, Error> {
    client
        .get(
            &["vaults", vault.as_str(), "life-events", event.as_str()],
            &[],
        )
        .await
}

/// `POST /vaults/{vault}/life-events`.
pub(crate) async fn create(
    client: &Client,
    vault: &VaultId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .post(&["vaults", vault.as_str(), "life-events"], body)
        .await
}

/// `PUT /vaults/{vault}/life-events/{life_event}`.
pub(crate) async fn update(
    client: &Client,
    vault: &VaultId,
    event: &LifeEventId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .put(
            &["vaults", vault.as_str(), "life-events", event.as_str()],
            body,
        )
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(change: impl FnOnce(&mut LifeEventFields)) -> LifeEventFields {
        let mut fields = LifeEventFields::default();
        change(&mut fields);
        fields
    }

    #[test]
    fn it_is_empty_when_no_field_is_given() {
        assert!(LifeEventFields::default().is_empty());
    }

    #[test]
    fn it_is_not_empty_when_any_one_field_is_given() {
        let changes = [
            with(|fields| fields.life_event_type = Some(LifeEventTypeId::new("meal"))),
            with(|fields| fields.happened_on = Some("2026-12-01".to_owned())),
            with(|fields| fields.participants = Some(vec![ContactId::new("pam-beesly")])),
            with(|fields| fields.title = Patch::Clear),
            with(|fields| fields.narrative = Patch::Clear),
            with(|fields| fields.location = Patch::Clear),
            with(|fields| fields.duration_in_minutes = Patch::Set(60)),
            with(|fields| fields.user_was_there = Some(true)),
        ];

        for change in changes {
            assert!(!change.is_empty(), "{change:?} counts as empty");
        }
    }
}
