/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use net::dns::{is_onion_host, parse_ip_literal};
use net_traits::transport_policy::{udp_allowed, webrtc_allowed};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[test]
fn ip_literals_skip_name_resolution() {
    assert_eq!(
        parse_ip_literal("192.0.2.1"),
        Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)))
    );
    assert_eq!(
        parse_ip_literal("[2001:db8::1]"),
        Some(IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)))
    );
    assert_eq!(parse_ip_literal("example.com"), None);
}

#[test]
fn onion_hosts_are_recognized() {
    assert!(is_onion_host("example.onion"));
    assert!(is_onion_host("Example.Onion."));
    assert!(!is_onion_host("example.com"));
}

#[test]
fn udp_and_webrtc_follow_the_embedder_network() {
    // This binary does not install a network, so both stay refused.
    assert!(!udp_allowed());
    assert!(!webrtc_allowed());
}
