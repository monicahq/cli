// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The vaults of the account.

use serde_json::Value;

use super::{Client, Error, VaultId};

/// `GET /vaults`: one page of the vaults.
pub(crate) async fn list(client: &Client, page: u32, limit: Option<u32>) -> Result<Value, Error> {
    client.page(&["vaults"], &[], page, limit).await
}

/// `GET /vaults/{vault}`: one vault.
pub(crate) async fn show(client: &Client, vault: &VaultId) -> Result<Value, Error> {
    client.get(&["vaults", vault.as_str()], &[]).await
}
