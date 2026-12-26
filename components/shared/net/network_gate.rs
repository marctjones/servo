/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! UDP and WebRTC stay refused until the embedder network allows them.

use std::sync::OnceLock;

type Gate = fn() -> bool;

static UDP_GATE: OnceLock<Gate> = OnceLock::new();
static WEBRTC_GATE: OnceLock<Gate> = OnceLock::new();

/// Register the embedder gates. The first successful call wins.
pub fn install(udp: Gate, webrtc: Gate) {
    let _ = UDP_GATE.set(udp);
    let _ = WEBRTC_GATE.set(webrtc);
}

/// Whether UDP paths may run. Absent embedder means refused.
pub fn udp_allowed() -> bool {
    UDP_GATE.get().is_some_and(|gate| gate())
}

/// Whether WebRTC may run. Absent embedder means refused.
pub fn webrtc_allowed() -> bool {
    WEBRTC_GATE.get().is_some_and(|gate| gate())
}
