// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The knowledge of a vault: folders, and notes written in Markdown.
//!
//! These lists answer without `meta`: Monica sends every record at once, so none is paged.

use serde::Serialize;
use serde_json::Value;

use super::{Client, Error, FolderId, NoteId, VaultId};

/// The body of `POST .../knowledge/folders`.
#[derive(Debug, Serialize)]
pub(crate) struct NewFolder {
    /// `name`.
    pub(crate) name: String,
}

/// The body of `POST .../knowledge/notes` and `PUT .../knowledge/notes/{note}`: what is not given
/// is not sent, and Monica keeps it.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Note {
    /// `title`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) title: Option<String>,
    /// `body`: the Markdown text, sent exactly as read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) body: Option<String>,
    /// `folder_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) folder_id: Option<FolderId>,
}

impl Note {
    /// Whether the change sends no field at all.
    pub(crate) fn is_empty(&self) -> bool {
        self.title.is_none() && self.body.is_none() && self.folder_id.is_none()
    }
}

/// `GET /vaults/{vault}/knowledge/folders`: every folder.
pub(crate) async fn folders(client: &Client, vault: &VaultId) -> Result<Value, Error> {
    client
        .get(&["vaults", vault.as_str(), "knowledge", "folders"], &[])
        .await
}

/// `POST /vaults/{vault}/knowledge/folders`.
pub(crate) async fn create_folder(
    client: &Client,
    vault: &VaultId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .post(&["vaults", vault.as_str(), "knowledge", "folders"], body)
        .await
}

/// `GET /vaults/{vault}/knowledge/notes`: every note, or those of one folder.
pub(crate) async fn notes(
    client: &Client,
    vault: &VaultId,
    folder: Option<&FolderId>,
) -> Result<Value, Error> {
    let query: Vec<(&str, &str)> = folder
        .map(|folder| ("folder", folder.as_str()))
        .into_iter()
        .collect();

    client
        .get(&["vaults", vault.as_str(), "knowledge", "notes"], &query)
        .await
}

/// `GET /vaults/{vault}/knowledge/search`: the notes and the lists matching the query.
pub(crate) async fn search(client: &Client, vault: &VaultId, query: &str) -> Result<Value, Error> {
    client
        .get(
            &["vaults", vault.as_str(), "knowledge", "search"],
            &[("query", query)],
        )
        .await
}

/// `GET /vaults/{vault}/knowledge/notes/{note}`: one note with its body.
pub(crate) async fn note(client: &Client, vault: &VaultId, note: &NoteId) -> Result<Value, Error> {
    client
        .get(
            &[
                "vaults",
                vault.as_str(),
                "knowledge",
                "notes",
                note.as_str(),
            ],
            &[],
        )
        .await
}

/// `POST /vaults/{vault}/knowledge/notes`.
pub(crate) async fn create_note(
    client: &Client,
    vault: &VaultId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .post(&["vaults", vault.as_str(), "knowledge", "notes"], body)
        .await
}

/// `PUT /vaults/{vault}/knowledge/notes/{note}`.
pub(crate) async fn update_note(
    client: &Client,
    vault: &VaultId,
    note: &NoteId,
    body: Vec<u8>,
) -> Result<Value, Error> {
    client
        .put(
            &[
                "vaults",
                vault.as_str(),
                "knowledge",
                "notes",
                note.as_str(),
            ],
            body,
        )
        .await
}
