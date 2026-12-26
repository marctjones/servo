/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Optional embedder parser for extended URLs the WHATWG parser rejects.
//!
//! Servo keeps a carrier URL internally. Accessors return the embedder's
//! parsed fields, so `http::unix///tmp/app.sock` keeps an absent host.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Fields the embedder parser returns for one URL.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtendedUrl {
    pub original: String,
    pub scheme: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

/// Installed by the embedder before the first URL parse.
pub trait ExtendedUrlParser: Send + Sync {
    fn parse(&self, input: &str) -> Option<ExtendedUrl>;
    fn join(&self, base: &str, input: &str) -> Option<ExtendedUrl>;
}

static PARSER: OnceLock<Arc<dyn ExtendedUrlParser>> = OnceLock::new();
static RECORDS: Mutex<Option<HashMap<String, &'static ExtendedUrl>>> = Mutex::new(None);

/// Install the embedder URL parser. A second install is refused.
pub fn install_extended_url_parser(parser: Arc<dyn ExtendedUrlParser>) -> Result<(), &'static str> {
    PARSER
        .set(parser)
        .map_err(|_| "extended URL parser is already installed")
}

/// Whether the embedder URL parser is installed.
pub fn parser_installed() -> bool {
    PARSER.get().is_some()
}

/// Parse `input` with the embedder parser, when one is installed.
pub fn parse_with_embedder(input: &str) -> Option<ExtendedUrl> {
    let parser = PARSER.get()?;
    parser.parse(input)
}

pub(crate) fn looks_extended(input: &str) -> bool {
    let input = input.trim();
    if input.starts_with("tor://") {
        return true;
    }
    let Some(scheme_end) = input.find(':') else {
        return false;
    };
    let scheme = &input[..scheme_end];
    let rest = &input[scheme_end + 1..];
    scheme.contains('+') || rest.starts_with(':')
}

pub(crate) fn parse_extended(input: &str) -> Option<&'static ExtendedUrl> {
    let parser = PARSER.get()?;
    let parsed = parser.parse(input)?;
    Some(remember(parsed))
}

pub(crate) fn join_extended(base: &str, input: &str) -> Option<&'static ExtendedUrl> {
    let parser = PARSER.get()?;
    let parsed = parser.join(base, input)?;
    Some(remember(parsed))
}

pub(crate) fn lookup(carrier: &str) -> Option<&'static ExtendedUrl> {
    let guard = RECORDS.lock().ok()?;
    guard.as_ref()?.get(carrier).copied()
}

fn remember(parsed: ExtendedUrl) -> &'static ExtendedUrl {
    let carrier = carrier_for(&parsed.original);
    let mut guard = RECORDS.lock().expect("extended URL map");
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(existing) = map.get(&carrier) {
        return existing;
    }
    let leaked: &'static ExtendedUrl = Box::leak(Box::new(parsed));
    map.insert(carrier, leaked);
    leaked
}

pub(crate) fn carrier_for(original: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in original.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("https://extended.rigging.invalid/{hash:016x}")
}
