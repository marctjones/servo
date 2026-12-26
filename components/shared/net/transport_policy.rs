/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! UDP and WebRTC follow the installed embedder network.
//!
//! A missing network refuses both. Servo does not keep a separate transport
//! policy that a load could consult.

/// Whether UDP paths may run. The embedder network is the authority.
pub fn udp_allowed() -> bool {
    crate::network_gate::udp_allowed()
}

/// Whether WebRTC may run. The embedder network is the authority.
pub fn webrtc_allowed() -> bool {
    crate::network_gate::webrtc_allowed()
}
