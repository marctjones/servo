/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Peer identity reported by the egress. A field is present only when known.

use malloc_size_of_derive::MallocSizeOf;
use serde::{Deserialize, Serialize};

/// Facts the egress actually observed. Missing facts stay absent.
#[derive(Clone, Debug, Default, Deserialize, Eq, MallocSizeOf, PartialEq, Serialize)]
pub struct Peer {
    pub local_name: Option<String>,
    pub remote_name: Option<String>,
    pub ip: Option<String>,
    pub port: Option<u16>,
    pub unix_uid: Option<u32>,
    pub unix_gid: Option<u32>,
    pub unix_pid: Option<u32>,
}

impl Peer {
    /// No peer facts are known.
    pub fn absent() -> Self {
        Self::default()
    }
}
