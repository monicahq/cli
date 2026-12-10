// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The user the key belongs to.

use serde_json::Value;

use super::{Client, Error};

/// `GET /me`: who the key belongs to, which also proves the key works.
pub(crate) async fn show(client: &Client) -> Result<Value, Error> {
    client.get(&["me"], &[]).await
}
