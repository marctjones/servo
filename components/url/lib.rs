/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

#![deny(unsafe_code)]
#![crate_name = "servo_url"]
#![crate_type = "rlib"]

pub mod encoding;
pub mod origin;

use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::net::IpAddr;
use std::ops::{Index, Range, RangeFrom, RangeFull, RangeTo};
use std::path::Path;
use std::str::FromStr;

use malloc_size_of::{MallocSizeOf, MallocSizeOfOps};
use rigging_contract::ParsedUrl;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use servo_arc::Arc;
pub use url::Host;
use url::{Position, Url};

pub use crate::origin::{ImmutableOrigin, MutableOrigin, OpaqueOrigin, OriginSnapshot};

const DATA_URL_DISPLAY_LENGTH: usize = 40;

#[derive(Debug)]
pub enum UrlError {
    SetUsername,
    SetIpHost,
    SetPassword,
    ToFilePath,
    FromFilePath,
}

/// Native stored URL. Identity is [`ParsedUrl::serialize`].
#[derive(Clone)]
struct StoredUrl {
    parsed: ParsedUrl,
    identity: String,
    standard: String,
    view: Option<Url>,
    view_arc: Option<Arc<Url>>,
}

#[derive(Clone)]
pub struct ServoUrl(Arc<StoredUrl>);

impl ServoUrl {
    pub fn from_url(url: Url) -> Self {
        Self::from_whatwg(url)
    }

    pub fn parse_with_base(base: Option<&Self>, input: &str) -> Result<Self, url::ParseError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(url::ParseError::RelativeUrlWithoutBase);
        }
        if let Ok(parsed) = ParsedUrl::parse(input) {
            return Ok(Self::from_parsed(parsed));
        }
        let Some(base) = base else {
            return Err(url::ParseError::RelativeUrlWithoutBase);
        };
        base.join(input)
    }

    pub fn into_string(self) -> String {
        self.as_str().to_string()
    }

    /// Standard WHATWG view, when one exists. This is not the history identity.
    pub fn into_url(self) -> Url {
        self.whatwg_view()
    }

    pub fn get_arc(&self) -> Arc<Url> {
        if let Some(view) = &self.0.view_arc {
            return view.clone();
        }
        Arc::new(self.whatwg_view())
    }

    fn whatwg_view(&self) -> Url {
        if let Some(view) = self.as_url() {
            return view.clone();
        }
        Url::parse(self.standard_str())
            .or_else(|_| Url::parse(self.as_str()))
            .unwrap_or_else(|_| Url::parse("data:,").expect("data:, is a valid URL"))
    }

    /// WHATWG view of the standard fields. Absent when WHATWG cannot represent the URL.
    pub fn as_url(&self) -> Option<&Url> {
        self.0.view.as_ref()
    }

    pub fn parse(input: &str) -> Result<Self, url::ParseError> {
        ParsedUrl::parse(input)
            .map(Self::from_parsed)
            .map_err(|_| url::ParseError::EmptyHost)
    }

    /// Stored parsed URL, including a pin the URL itself carried.
    pub fn parsed(&self) -> &ParsedUrl {
        &self.0.parsed
    }

    pub fn standard_str(&self) -> &str {
        &self.0.standard
    }

    pub fn cannot_be_a_base(&self) -> bool {
        cannot_be_a_base_scheme(self.scheme())
    }

    pub fn domain(&self) -> Option<&str> {
        let host = self.host_str()?;
        match Host::parse(host) {
            Ok(Host::Domain(_)) => Some(host),
            _ => None,
        }
    }

    pub fn fragment(&self) -> Option<&str> {
        self.0.parsed.fragment.as_deref()
    }

    pub fn path(&self) -> &str {
        if let Some(view) = self.as_url() {
            return view.path();
        }
        &self.0.parsed.path
    }

    pub fn origin(&self) -> ImmutableOrigin {
        if let Some(view) = self.as_url() {
            return ImmutableOrigin::new(view);
        }
        if self.scheme() == "file" {
            return ImmutableOrigin::new_opaque_for_file();
        }
        let Some(host) = self.host_str() else {
            return ImmutableOrigin::new_opaque();
        };
        let Ok(host) = Host::parse(host) else {
            return ImmutableOrigin::new_opaque();
        };
        let port = self.port_or_known_default().unwrap_or(0);
        ImmutableOrigin::Tuple(self.scheme().to_string(), host, port)
    }

    pub fn scheme(&self) -> &str {
        &self.0.parsed.scheme
    }

    pub fn is_secure_scheme(&self) -> bool {
        let scheme = self.scheme();
        scheme == "https" || scheme == "wss"
    }

    /// <https://fetch.spec.whatwg.org/#local-scheme>
    pub fn is_local_scheme(&self) -> bool {
        let scheme = self.scheme();
        scheme == "about" || scheme == "blob" || scheme == "data"
    }

    /// <https://url.spec.whatwg.org/#special-scheme>
    pub fn is_special_scheme(&self) -> bool {
        let scheme = self.scheme();
        scheme == "ftp"
            || scheme == "file"
            || scheme == "http"
            || scheme == "https"
            || scheme == "ws"
            || scheme == "wss"
    }

    /// Native identity with the fragment excluded, including a stored pin.
    pub fn is_equal_excluding_fragments(&self, other: &ServoUrl) -> bool {
        native_excluding_fragment(self) == native_excluding_fragment(other)
    }

    pub fn as_str(&self) -> &str {
        &self.0.identity
    }

    pub fn set_username(&mut self, user: &str) -> Result<(), UrlError> {
        if self.cannot_be_a_base() {
            return Err(UrlError::SetUsername);
        }
        self.mutate(|parsed| {
            parsed.username = if user.is_empty() {
                None
            } else {
                Some(user.to_string())
            };
        });
        Ok(())
    }

    pub fn set_ip_host(&mut self, addr: IpAddr) -> Result<(), UrlError> {
        if self.cannot_be_a_base() {
            return Err(UrlError::SetIpHost);
        }
        self.mutate(|parsed| {
            parsed.host = Some(addr.to_string());
        });
        Ok(())
    }

    pub fn set_password(&mut self, pass: Option<&str>) -> Result<(), UrlError> {
        if self.cannot_be_a_base() {
            return Err(UrlError::SetPassword);
        }
        self.mutate(|parsed| {
            parsed.password = pass.map(str::to_string);
        });
        Ok(())
    }

    pub fn set_fragment(&mut self, fragment: Option<&str>) {
        self.mutate(|parsed| {
            parsed.fragment = fragment
                .filter(|value| !value.is_empty())
                .map(str::to_string);
        });
    }

    pub fn set_scheme(&mut self, scheme: &str) -> Result<(), ()> {
        if scheme.is_empty() {
            return Err(());
        }
        let special = self.is_special_scheme();
        let next_special = matches!(scheme, "ftp" | "file" | "http" | "https" | "ws" | "wss");
        if special != next_special && (special || next_special) {
            // Allow http/https <-> ws/wss upgrades used by Servo.
            let http_family = |value: &str| matches!(value, "http" | "https" | "ws" | "wss");
            if !(http_family(self.scheme()) && http_family(scheme)) {
                return Err(());
            }
        }
        self.mutate(|parsed| {
            parsed.scheme = scheme.to_string();
        });
        Ok(())
    }

    pub fn set_host(&mut self, host: Option<&str>) -> Result<(), ()> {
        if self.cannot_be_a_base() {
            return Err(());
        }
        self.mutate(|parsed| {
            parsed.host = host.filter(|value| !value.is_empty()).map(str::to_string);
        });
        Ok(())
    }

    pub fn set_path(&mut self, path: &str) {
        self.mutate(|parsed| {
            parsed.path = path.to_string();
        });
    }

    pub fn set_query(&mut self, query: Option<&str>) {
        self.mutate(|parsed| {
            parsed.query = query.map(str::to_string);
        });
    }

    pub fn set_port(&mut self, port: Option<u16>) -> Result<(), ()> {
        if self.host().is_none() || self.cannot_be_a_base() || self.scheme() == "file" {
            return Err(());
        }
        self.mutate(|parsed| {
            parsed.port = port;
        });
        Ok(())
    }

    pub fn set_query_pairs<I, K>(&mut self, pairs: I)
    where
        I: IntoIterator<Item = (K, String)>,
        K: AsRef<str>,
    {
        let mut serializer = url::form_urlencoded::Serializer::new(String::new());
        for (name, value) in pairs {
            serializer.append_pair(name.as_ref(), &value);
        }
        let query = serializer.finish();
        self.set_query(if query.is_empty() { None } else { Some(&query) });
    }

    pub fn username(&self) -> &str {
        self.0.parsed.username.as_deref().unwrap_or("")
    }

    pub fn password(&self) -> Option<&str> {
        self.0.parsed.password.as_deref()
    }

    pub fn to_file_path(&self) -> Result<::std::path::PathBuf, UrlError> {
        if let Some(view) = self.as_url() {
            return view.to_file_path().map_err(|_| UrlError::ToFilePath);
        }
        if self.scheme() != "file" {
            return Err(UrlError::ToFilePath);
        }
        Ok(Path::new(self.path()).to_path_buf())
    }

    pub fn host(&self) -> Option<url::Host<&str>> {
        let host = self.host_str()?;
        match Host::parse(host) {
            Ok(Host::Domain(_)) => Some(Host::Domain(host)),
            Ok(Host::Ipv4(_)) => host.parse().ok().map(Host::Ipv4),
            Ok(Host::Ipv6(_)) => {
                let trimmed = host.trim_start_matches('[').trim_end_matches(']');
                trimmed.parse().ok().map(Host::Ipv6)
            },
            Err(_) => None,
        }
    }

    pub fn host_str(&self) -> Option<&str> {
        self.0.parsed.host.as_deref()
    }

    pub fn port(&self) -> Option<u16> {
        self.0.parsed.port
    }

    pub fn port_or_known_default(&self) -> Option<u16> {
        self.port().or_else(|| match self.scheme() {
            "http" | "ws" => Some(80),
            "https" | "wss" => Some(443),
            "ftp" => Some(21),
            _ => None,
        })
    }

    pub fn join(&self, input: &str) -> Result<ServoUrl, url::ParseError> {
        self.0
            .parsed
            .join(input)
            .map(Self::from_parsed)
            .map_err(|_| url::ParseError::EmptyHost)
    }

    pub fn path_segments(&self) -> Option<::std::str::Split<'_, char>> {
        if self.cannot_be_a_base() {
            None
        } else {
            Some(self.path().get(1..).unwrap_or("").split('/'))
        }
    }

    pub fn query(&self) -> Option<&str> {
        self.0.parsed.query.as_deref()
    }

    pub fn query_pairs(&self) -> Vec<(String, String)> {
        self.query()
            .map(|query| {
                url::form_urlencoded::parse(query.as_bytes())
                    .into_owned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn from_file_path<P: AsRef<Path>>(path: P) -> Result<Self, UrlError> {
        Url::from_file_path(path)
            .map(Self::from_url)
            .map_err(|_| UrlError::FromFilePath)
    }

    /// Return a non-standard shortened form of the URL. Mainly intended to be
    /// used for debug printing in a constrained space (e.g., thread names).
    pub fn debug_compact(&self) -> impl std::fmt::Display + '_ {
        match self.scheme() {
            "http" | "https" => {
                // Strip `scheme://`, which is hardly useful for identifying websites
                let mut st = self.as_str();
                st = st.strip_prefix(self.scheme()).unwrap_or(st);
                st = st.strip_prefix(':').unwrap_or(st);
                st = st.trim_start_matches('/');

                // Don't want to return an empty string
                if st.is_empty() {
                    st = self.as_str();
                }

                st
            },
            "file" => {
                // The only useful part in a `file` URL is usually only the last
                // few components
                let path = self.path();
                let i = path.rfind('/');
                let i = i.map(|i| path[..i].rfind('/').unwrap_or(i));
                match i {
                    None | Some(0) => path,
                    Some(i) => &path[i + 1..],
                }
            },
            _ => self.as_str(),
        }
    }

    /// <https://w3c.github.io/webappsec-secure-contexts/#potentially-trustworthy-url>
    pub fn is_potentially_trustworthy(&self) -> bool {
        // Step 1. If url is "about:blank" or "about:srcdoc", return "Potentially Trustworthy".
        if self.as_str() == "about:blank" || self.as_str() == "about:srcdoc" {
            return true;
        }

        // Step 2. If url’s scheme is "data", return "Potentially Trustworthy".
        if self.scheme() == "data" {
            return true;
        }

        // Step 3. Return the result of executing § 3.1 Is origin potentially trustworthy? on url’s origin.
        self.origin().is_potentially_trustworthy()
    }

    /// <https://html.spec.whatwg.org/multipage/#matches-about:blank>
    /// <https://html.spec.whatwg.org/multipage/#matches-about:srcdoc>
    fn matches_about_url(&self, path_string: &str) -> bool {
        // its scheme is "about",
        if self.scheme() != "about" {
            return false;
        }

        // its path contains a single string "blank",
        // its path contains a single string "srcdoc",
        let path_matches = self.path() == path_string;

        // its username and password are the empty string,
        let empty_username_and_password = self.username().is_empty() && self.password().is_none();

        // and its host is null.
        let null_host = self.host().is_none();

        path_matches && empty_username_and_password && null_host
    }

    /// <https://html.spec.whatwg.org/multipage/#matches-about:blank>
    pub fn matches_about_blank(&self) -> bool {
        self.matches_about_url("blank")
    }

    /// <https://html.spec.whatwg.org/multipage/#matches-about:srcdoc>
    pub fn matches_about_srcdoc(&self) -> bool {
        // > its query is null
        self.matches_about_url("srcdoc") && self.query().is_none()
    }

    fn from_parsed(mut parsed: ParsedUrl) -> Self {
        let identity = parsed.serialize();
        parsed.original = identity.clone();
        let standard = parsed.serialize_standard();
        let view = standard_view(&parsed, &standard);
        let view_arc = view.clone().map(Arc::new);
        ServoUrl(Arc::new(StoredUrl {
            parsed,
            identity,
            standard,
            view,
            view_arc,
        }))
    }

    fn from_whatwg(url: Url) -> Self {
        let scheme = url.scheme();
        if scheme.contains('+') || scheme == "tor" {
            return Self::from_parsed(parsed_from_whatwg_without_alias(&url));
        }
        match ParsedUrl::parse(url.as_str()) {
            Ok(parsed) if parsed.egress.is_none() => Self::from_parsed(parsed),
            _ => Self::from_parsed(parsed_from_whatwg_without_alias(&url)),
        }
    }

    fn mutate(&mut self, update: impl FnOnce(&mut ParsedUrl)) {
        let stored = Arc::make_mut(&mut self.0);
        update(&mut stored.parsed);
        let rebuilt = Self::from_parsed(stored.parsed.clone());
        *stored = (*rebuilt.0).clone();
    }

    fn index_str(&self) -> &str {
        if self.0.view.is_some() {
            self.standard_str()
        } else {
            self.as_str()
        }
    }
}

fn cannot_be_a_base_scheme(scheme: &str) -> bool {
    matches!(scheme, "about" | "data" | "blob" | "javascript")
}

fn standard_view(parsed: &ParsedUrl, standard: &str) -> Option<Url> {
    let view = Url::parse(standard).ok()?;
    if view.scheme() != parsed.scheme {
        return None;
    }
    if view.host_str() != parsed.host.as_deref()
        && !(view.host_str().is_none() && parsed.host.is_none())
    {
        return None;
    }
    Some(view)
}

fn parsed_from_whatwg_without_alias(url: &Url) -> ParsedUrl {
    let host = url
        .host_str()
        .map(str::to_string)
        .filter(|value| !value.is_empty());
    ParsedUrl {
        original: url.as_str().to_string(),
        scheme: url.scheme().to_string(),
        egress: None,
        username: if url.username().is_empty() {
            None
        } else {
            Some(url.username().to_string())
        },
        password: url.password().map(str::to_string),
        host,
        port: url.port(),
        path: url.path().to_string(),
        query: url.query().map(str::to_string),
        fragment: url.fragment().map(str::to_string),
    }
}

fn native_excluding_fragment(url: &ServoUrl) -> String {
    let mut parsed = url.parsed().clone();
    parsed.fragment = None;
    parsed.serialize()
}

impl fmt::Display for ServoUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        self.as_str().fmt(formatter)
    }
}

impl fmt::Debug for ServoUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        let url_string = self.as_str();
        if self.scheme() != "data" || url_string.len() <= DATA_URL_DISPLAY_LENGTH {
            return url_string.fmt(formatter);
        }

        let mut hasher = DefaultHasher::new();
        hasher.write(self.as_str().as_bytes());

        format!(
            "{}... ({:x})",
            url_string
                .chars()
                .take(DATA_URL_DISPLAY_LENGTH)
                .collect::<String>(),
            hasher.finish()
        )
        .fmt(formatter)
    }
}

impl PartialEq for ServoUrl {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for ServoUrl {}

impl PartialOrd for ServoUrl {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ServoUrl {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Hash for ServoUrl {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl Serialize for ServoUrl {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_str().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ServoUrl {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        ServoUrl::parse(&value).map_err(serde::de::Error::custom)
    }
}

impl MallocSizeOf for ServoUrl {
    fn size_of(&self, ops: &mut MallocSizeOfOps) -> usize {
        self.0.parsed.original.size_of(ops)
            + self.0.parsed.scheme.size_of(ops)
            + self.0.parsed.egress.size_of(ops)
            + self.0.parsed.username.size_of(ops)
            + self.0.parsed.password.size_of(ops)
            + self.0.parsed.host.size_of(ops)
            + self.0.parsed.path.size_of(ops)
            + self.0.parsed.query.size_of(ops)
            + self.0.parsed.fragment.size_of(ops)
            + self.0.identity.size_of(ops)
            + self.0.standard.size_of(ops)
            + self.0.view.size_of(ops)
    }
}

impl Index<RangeFull> for ServoUrl {
    type Output = str;
    fn index(&self, _: RangeFull) -> &str {
        self.index_str()
    }
}

impl Index<RangeFrom<Position>> for ServoUrl {
    type Output = str;
    fn index(&self, range: RangeFrom<Position>) -> &str {
        match self.as_url() {
            Some(view) => &view[range],
            None => self.index_str(),
        }
    }
}

impl Index<RangeTo<Position>> for ServoUrl {
    type Output = str;
    fn index(&self, range: RangeTo<Position>) -> &str {
        match self.as_url() {
            Some(view) => &view[range],
            None => self.index_str(),
        }
    }
}

impl Index<Range<Position>> for ServoUrl {
    type Output = str;
    fn index(&self, range: Range<Position>) -> &str {
        match self.as_url() {
            Some(view) => &view[range],
            None => self.index_str(),
        }
    }
}

impl From<Url> for ServoUrl {
    fn from(url: Url) -> Self {
        ServoUrl::from_url(url)
    }
}

impl From<Arc<Url>> for ServoUrl {
    fn from(url: Arc<Url>) -> Self {
        ServoUrl::from_url((*url).clone())
    }
}

impl FromStr for ServoUrl {
    type Err = url::ParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        ServoUrl::parse(value)
    }
}
