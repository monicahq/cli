// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The contacts of a vault, their names, and the values of their template's sections.

use serde::Serialize;
use serde_json::Value;

use super::{Client, ContactId, Error, Patch, SectionId, VaultId};

/// The name fields of a contact, as `POST .../contacts` and `PUT .../name` take them.
#[derive(Debug, Default, Serialize)]
pub(crate) struct ContactName {
    /// `prefix`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) prefix: Patch<String>,
    /// `first_name`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) first_name: Patch<String>,
    /// `middle_name`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) middle_name: Patch<String>,
    /// `last_name`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) last_name: Patch<String>,
    /// `suffix`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) suffix: Patch<String>,
    /// `maiden_name`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) maiden_name: Patch<String>,
    /// `nickname`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) nickname: Patch<String>,
    /// `name_order`.
    #[serde(skip_serializing_if = "Patch::is_unchanged")]
    pub(crate) name_order: Patch<String>,
}

impl ContactName {
    /// Whether the change sends no field at all.
    pub(crate) fn is_empty(&self) -> bool {
        [
            &self.prefix,
            &self.first_name,
            &self.middle_name,
            &self.last_name,
            &self.suffix,
            &self.maiden_name,
            &self.nickname,
            &self.name_order,
        ]
        .iter()
        .all(|field| field.is_unchanged())
    }
}

/// The body of `POST /vaults/{vault}/contacts`.
#[derive(Debug, Serialize)]
pub(crate) struct NewContact {
    /// The name of the contact.
    #[serde(flatten)]
    pub(crate) name: ContactName,
    /// `structure_version_id`: the template version the contact follows; the vault's default when none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) structure_version_id: Option<u64>,
}

/// `GET /vaults/{vault}/contacts`: one page of the contacts, narrowed by the query given.
pub(crate) async fn list(
    client: &Client,
    vault: &VaultId,
    query: &[(&str, &str)],
    page: u32,
    limit: Option<u32>,
) -> Result<Value, Error> {
    client
        .page(&["vaults", vault.as_str(), "contacts"], query, page, limit)
        .await
}

/// `GET /vaults/{vault}/contacts/{contact}`: one contact.
pub(crate) async fn show(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
) -> Result<Value, Error> {
    client
        .get(
            &["vaults", vault.as_str(), "contacts", contact.as_str()],
            &[],
        )
        .await
}

/// `POST /vaults/{vault}/contacts`: creates a contact from a JSON body.
pub(crate) async fn create(
    client: &Client,
    vault: &VaultId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .post(&["vaults", vault.as_str(), "contacts"], body)
        .await
}

/// `PUT /vaults/{vault}/contacts/{contact}/name`: changes the name fields the body holds.
pub(crate) async fn update_name(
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
                "name",
            ],
            body,
        )
        .await
}

/// `GET /vaults/{vault}/contacts/{contact}/pages`: the pages, sections and fields of a contact.
pub(crate) async fn pages(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
) -> Result<Value, Error> {
    client
        .get(
            &[
                "vaults",
                vault.as_str(),
                "contacts",
                contact.as_str(),
                "pages",
            ],
            &[],
        )
        .await
}

/// `PUT /vaults/{vault}/contacts/{contact}/sections/{section}`: writes the values of one section.
pub(crate) async fn update_section(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
    section: &SectionId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .put(
            &[
                "vaults",
                vault.as_str(),
                "contacts",
                contact.as_str(),
                "sections",
                section.as_str(),
            ],
            body,
        )
        .await
}
