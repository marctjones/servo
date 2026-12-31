/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use servo_url::ServoUrl;

use crate::dom::bindings::str::USVString;

#[derive(MallocSizeOf)]
pub(crate) struct UrlHelper;

#[expect(non_snake_case)]
impl UrlHelper {
    pub(crate) fn Origin(url: &ServoUrl) -> USVString {
        USVString(url.origin().ascii_serialization().into_owned())
    }
    pub(crate) fn Href(url: &ServoUrl) -> USVString {
        USVString(url.standard_str().to_owned())
    }
    pub(crate) fn Hash(url: &ServoUrl) -> USVString {
        USVString(match url.fragment() {
            Some(fragment) if !fragment.is_empty() => format!("#{fragment}"),
            _ => String::new(),
        })
    }
    pub(crate) fn Host(url: &ServoUrl) -> USVString {
        USVString(match (url.host_str(), url.port()) {
            (Some(host), Some(port)) => format!("{host}:{port}"),
            (Some(host), None) => host.to_owned(),
            _ => String::new(),
        })
    }
    pub(crate) fn Port(url: &ServoUrl) -> USVString {
        USVString(url.port().map(|port| port.to_string()).unwrap_or_default())
    }
    pub(crate) fn Search(url: &ServoUrl) -> USVString {
        USVString(match url.query() {
            Some(query) if !query.is_empty() => format!("?{query}"),
            _ => String::new(),
        })
    }
    pub(crate) fn Hostname(url: &ServoUrl) -> USVString {
        USVString(url.host_str().unwrap_or("").to_owned())
    }
    pub(crate) fn Password(url: &ServoUrl) -> USVString {
        USVString(url.password().unwrap_or("").to_owned())
    }
    pub(crate) fn Pathname(url: &ServoUrl) -> USVString {
        USVString(url.path().to_owned())
    }
    pub(crate) fn Protocol(url: &ServoUrl) -> USVString {
        USVString(format!("{}:", url.scheme()))
    }
    pub(crate) fn Username(url: &ServoUrl) -> USVString {
        USVString(url.username().to_owned())
    }
    pub(crate) fn SetHash(url: &mut ServoUrl, value: USVString) {
        let fragment = value.0.strip_prefix('#').unwrap_or(&value.0);
        url.set_fragment(if fragment.is_empty() {
            None
        } else {
            Some(fragment)
        });
    }
    pub(crate) fn SetHost(url: &mut ServoUrl, value: USVString) {
        let _ = url.set_host(Some(&value.0));
    }
    pub(crate) fn SetPort(url: &mut ServoUrl, value: USVString) {
        if value.0.is_empty() {
            let _ = url.set_port(None);
        } else if let Ok(port) = value.0.parse() {
            let _ = url.set_port(Some(port));
        }
    }
    pub(crate) fn SetSearch(url: &mut ServoUrl, value: USVString) {
        let query = value.0.strip_prefix('?').unwrap_or(&value.0);
        url.set_query(if query.is_empty() { None } else { Some(query) });
    }
    pub(crate) fn SetPathname(url: &mut ServoUrl, value: USVString) {
        url.set_path(&value.0);
    }
    pub(crate) fn SetHostname(url: &mut ServoUrl, value: USVString) {
        let _ = url.set_host(Some(&value.0));
    }
    pub(crate) fn SetPassword(url: &mut ServoUrl, value: USVString) {
        let _ = url.set_password(if value.0.is_empty() {
            None
        } else {
            Some(&value.0)
        });
    }
    pub(crate) fn SetProtocol(url: &mut ServoUrl, value: USVString) {
        let scheme = value.0.strip_suffix(':').unwrap_or(&value.0);
        let _ = url.set_scheme(scheme);
    }
    pub(crate) fn SetUsername(url: &mut ServoUrl, value: USVString) {
        let _ = url.set_username(&value.0);
    }
}
