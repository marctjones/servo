/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use net::dns::{is_onion_host, parse_ip_literal};
use net_traits::transport::Transport;
use net_traits::transport_policy::{
    route_http_transport, set_transport_policy, set_udp_allowed, udp_allowed,
};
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
fn udp_policy_can_be_turned_off() {
    // The embedder network is the authority. set_udp_allowed stays for the Rigging pin.
    set_udp_allowed(false);
    assert!(!udp_allowed());
    set_udp_allowed(true);
    assert!(!udp_allowed());
}

#[test]
fn transport_policy_routes_tor_only_and_local_only() {
    set_transport_policy(false, false, true, false);
    assert_eq!(
        route_http_transport(Transport::Tcp, false).unwrap(),
        Transport::Tor
    );
    assert_eq!(
        route_http_transport(Transport::Tcp, true).unwrap(),
        Transport::Tor
    );
    assert!(route_http_transport(Transport::Unix, false).is_err());

    set_transport_policy(false, true, false, false);
    assert!(route_http_transport(Transport::Tcp, false).is_err());
    assert!(route_http_transport(Transport::Tor, false).is_err());
    assert!(route_http_transport(Transport::Tcp, true).is_err());
    assert_eq!(
        route_http_transport(Transport::Unix, false).unwrap(),
        Transport::Unix
    );
    set_transport_policy(true, true, true, true);
}
