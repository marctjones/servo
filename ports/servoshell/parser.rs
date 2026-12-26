/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
use std::path::{Path, PathBuf};

use servo::net::transport_url::{Transport, TransportUrl};
use servo::{RequestTransport, ServoUrl, is_reg_domain};

fn parsed_transport_url(input: &str) -> Option<(ServoUrl, RequestTransport, Option<String>)> {
    let transport_url = TransportUrl::parse(input).ok()?;
    let transport = request_transport(*transport_url.transport());
    let socket_path = transport_url.unix_socket_path().map(|s| s.to_string());
    Some((transport_url.into_url(), transport, socket_path))
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
pub fn parse_url_or_filename(cwd: &Path, input: &str) -> Result<ServoUrl, ()> {
    if let Some((url, _, _)) = parsed_transport_url(input) {
        return Ok(url);
    }
    match ServoUrl::parse(input) {
        Ok(url) => Ok(url),
        Err(url::ParseError::RelativeUrlWithoutBase) => {
            url::Url::from_file_path(&*cwd.join(input)).map(ServoUrl::from_url)
        },
        Err(_) => Err(()),
    }
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
pub fn get_default_url(
    url_opt: Option<&str>,
    cwd: impl AsRef<Path>,
    exists: impl FnOnce(&PathBuf) -> bool,
    preferences: &crate::prefs::ServoShellPreferences,
) -> (ServoUrl, RequestTransport, Option<String>) {
    // If the url is not provided, we fallback to the homepage in prefs,
    // or a blank page in case the homepage is not set either.
    let mut new_url = None;
    let cmdline_url = url_opt.map(|s| s.to_string()).and_then(|url_string| {
        parse_url_or_filename(cwd.as_ref(), &url_string)
            .inspect_err(|&error| {
                log::warn!("URL parsing failed ({:?}).", error);
            })
            .ok()
    });

    if let Some(url) = cmdline_url.clone() {
        // Check if the URL path corresponds to a file
        match (url.scheme(), url.host(), url.to_file_path()) {
            ("file", None, Ok(ref path)) if exists(path) => {
                new_url = cmdline_url.map(|url| (url, RequestTransport::Tcp, None));
            },
            (scheme, None, Err(_)) if is_localhost(scheme) || is_domain_like(scheme) => {
                new_url = parsed_transport_url(&format!("http://{}:{}", scheme, url.path()));
            },
            _ => {},
        }
    }

    #[allow(
        clippy::collapsible_if,
        reason = "let chains are not available in 1.85"
    )]
    if new_url.is_none() {
        if let Some(url_opt) = url_opt {
            new_url = location_bar_input_to_url(url_opt, &preferences.searchpage);
        }
    }

    if new_url.is_none() {
        new_url = location_bar_input_to_url(&preferences.homepage, &preferences.searchpage);
    }

    new_url.unwrap_or_else(|| {
        (
            ServoUrl::parse("about:blank").unwrap(),
            RequestTransport::Tcp,
            None,
        )
    })
}

/// Interpret an input URL.
///
/// Every URL that the transport parser accepts keeps that parser's transport.
/// Strings the transport parser rejects, such as search terms and `about:`
/// pages, still use the shell's file, domain, and search helpers.
pub(crate) fn location_bar_input_to_url(
    request: &str,
    searchpage: &str,
) -> Option<(ServoUrl, RequestTransport, Option<String>)> {
    let request = request.trim();

    if let Some(parsed) = parsed_transport_url(request) {
        return Some(parsed);
    }

    let input_url = ServoUrl::parse(request).ok();
    let url = if let Some(url) = input_url {
        match (url.scheme(), url.host(), url.to_file_path()) {
            (scheme, None, Err(_)) if is_localhost(scheme) || is_domain_like(scheme) => {
                return parsed_transport_url(&format!("http://{}:{}", scheme, url.path()));
            },
            _ => Some(url),
        }
    } else {
        try_as_file(request)
            .or_else(|| try_as_domain(request))
            .or_else(|| try_as_search_page(request, searchpage))
    }?;
    if let Some(parsed) = parsed_transport_url(url.as_str()) {
        return Some(parsed);
    }
    Some((url, RequestTransport::Tcp, None))
}

fn request_transport(transport: Transport) -> RequestTransport {
    match transport {
        Transport::Tcp => RequestTransport::Tcp,
        Transport::Unix => RequestTransport::Unix,
        Transport::Quic => RequestTransport::Quic,
        Transport::Tor => RequestTransport::Tor,
    }
}

fn try_as_file(request: &str) -> Option<ServoUrl> {
    if request.starts_with('/') {
        return ServoUrl::parse(&format!("file://{}", request)).ok();
    }
    None
}

fn try_as_domain(request: &str) -> Option<ServoUrl> {
    if !request.contains(' ') && is_reg_domain(request) || is_domain_like(request) {
        return parsed_transport_url(&format!("https://{}", request)).map(|(url, _, _)| url);
    }
    None
}

fn try_as_search_page(request: &str, searchpage: &str) -> Option<ServoUrl> {
    if request.is_empty() {
        return None;
    }
    ServoUrl::parse(&searchpage.replace("%s", request)).ok()
}

fn is_domain_like(s: &str) -> bool {
    !s.starts_with('/') && s.contains('/') ||
        (!s.contains(' ') && !s.starts_with('.') && s.split('.').count() > 1)
}

fn is_localhost(s: &str) -> bool {
    s == "localhost"
}
