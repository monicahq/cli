// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Keep in touch: whom Monica says to reach out to, and snoozing a contact's rhythm.

use serde::Serialize;
use serde_json::Value;

use super::{Client, ContactId, Error, VaultId};

/// The body of `PUT .../contacts/{contact}/rhythm/snooze`.
#[derive(Debug, Serialize)]
pub(crate) struct Snooze {
    /// `until`, as `YYYY-MM-DD`.
    pub(crate) until: String,
}

/// `GET /vaults/{vault}/keep-in-touch`: one page of contacts with a rhythm, in Monica's order.
pub(crate) async fn list(
    client: &Client,
    vault: &VaultId,
    query: &[(&str, &str)],
    page: u32,
    limit: Option<u32>,
) -> Result<Value, Error> {
    client
        .page(
            &["vaults", vault.as_str(), "keep-in-touch"],
            query,
            page,
            limit,
        )
        .await
}

/// `PUT /vaults/{vault}/contacts/{contact}/rhythm/snooze`.
pub(crate) async fn snooze(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .put(
            &[
                "vaults",
                vault.as_str(),
                "contacts",
                contact.as_str(),
                "rhythm",
                "snooze",
            ],
            body,
        )
        .await
}
