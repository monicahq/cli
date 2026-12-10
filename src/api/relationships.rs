// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The relationship types of the account and the relationships of a contact.

use serde::Serialize;
use serde_json::Value;

use super::{Client, ContactId, Error, RelationshipId, RelationshipTypeId, VaultId};

/// The body of `POST /vaults/{vault}/contacts/{contact}/relationships`.
#[derive(Debug, Serialize)]
pub(crate) struct NewRelationship {
    /// `relationship_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) relationship_type: Option<RelationshipTypeId>,
    /// `other_contact`: the contact at the other end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) other_contact: Option<ContactId>,
    /// `holds_role_a`: whether the contact holds the first role of the type; Monica's default when none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) holds_role_a: Option<bool>,
}

/// `GET /relationship-types`: one page of the relationship types.
pub(crate) async fn types(client: &Client, page: u32, limit: Option<u32>) -> Result<Value, Error> {
    client.page(&["relationship-types"], &[], page, limit).await
}

/// `GET /vaults/{vault}/contacts/{contact}/relationships`: one page of a contact's relationships.
pub(crate) async fn list(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
    page: u32,
    limit: Option<u32>,
) -> Result<Value, Error> {
    client
        .page(
            &[
                "vaults",
                vault.as_str(),
                "contacts",
                contact.as_str(),
                "relationships",
            ],
            &[],
            page,
            limit,
        )
        .await
}

/// `POST /vaults/{vault}/contacts/{contact}/relationships`: links the contact from a JSON body.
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
                "relationships",
            ],
            body,
        )
        .await
}

/// `DELETE /vaults/{vault}/contacts/{contact}/relationships/{relationship}`.
pub(crate) async fn delete(
    client: &Client,
    vault: &VaultId,
    contact: &ContactId,
    relationship: &RelationshipId,
) -> Result<Value, Error> {
    client
        .delete(&[
            "vaults",
            vault.as_str(),
            "contacts",
            contact.as_str(),
            "relationships",
            relationship.as_str(),
        ])
        .await
}
