// SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The identifiers the API addresses records by, one type each so they cannot be swapped.

use serde::{Deserialize, Serialize};

/// A vault, by its id or its slug.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct VaultId(String);

impl VaultId {
    /// Wraps the identifier given on the command line, in the environment or in the profile.
    pub(crate) fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The identifier, as it goes into a path.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
