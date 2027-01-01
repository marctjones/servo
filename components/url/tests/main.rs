/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use std::path::Path;
use std::str::FromStr;

use servo_url::ServoUrl;
use url::Url;

#[test]
fn test_matches_about_blank_matches_simple_about_blank() {
    let mut url = ServoUrl::from_str("about:blank").unwrap();
    assert!(url.matches_about_blank());

    // Cannot set password.
    assert!(url.set_password(Some("Test")).is_err());
    assert!(url.matches_about_blank());

    // Cannot set username.
    assert!(url.set_username("user1").is_err());
    assert!(url.matches_about_blank());

    // Note: cannot set host, `set_host` not available on `ServoUrl`.
    assert!(url.host().is_none());
}

#[test]
fn test_matches_about_blank_doest_matches_fake_about_blank() {
    let url = ServoUrl::from_str("about:blank2").unwrap();
    assert!(!url.matches_about_blank());
}

#[test]
fn test_matches_about_blank_does_not_match() {
    let mut url = ServoUrl::from_str("ftp://user1:secret1@example.com").unwrap();
    assert!(!url.matches_about_blank());

    url.set_password(Some("Test")).unwrap();
    assert!(!url.matches_about_blank());

    url.set_username("user1").unwrap();
    assert!(!url.matches_about_blank());
}

#[test]
fn test_matches_about_blank_does_not_match_from_other_url() {
    let mut url = Url::parse("https://example.com").unwrap();

    // Cannot construct something passing off like about:blank from url.
    assert!(url.set_scheme("about").is_err());
    assert!(url.set_host(None).is_err());
    assert!(url.set_password(Some("Test")).is_ok());
    url.set_path("blank");

    let servo_url = ServoUrl::from_url(url);
    assert!(!servo_url.matches_about_blank());
}

#[test]
fn test_matches_about_blank_does_not_match_invariants_maintained_from_url() {
    // Invariants of about:blank maintained at the url level as well.
    let mut url = Url::parse("about:blank").unwrap();

    // Cannot set password.
    assert!(url.set_password(Some("Test")).is_err());

    // Cannot set username.
    assert!(url.set_username("user1").is_err());

    // Cannot set host.
    assert!(url.set_host(Some("rust-lang.org")).is_err());

    let servo_url = ServoUrl::from_url(url.clone());
    assert!(servo_url.matches_about_blank());

    // Can set path, but match will fail.
    url.set_path("test");
    let servo_url = ServoUrl::from_url(url);
    assert!(!servo_url.matches_about_blank());
}

#[test]
fn test_file_urls_are_potentially_trustworthy() {
    let path = Path::new(&env!("CARGO_MANIFEST_PATH"))
        .canonicalize()
        .unwrap();
    let url: ServoUrl = ServoUrl::from_file_path(path.clone()).unwrap();

    assert!(url.origin().is_potentially_trustworthy())
}

#[test]
fn native_extended_urls_store_without_a_carrier() {
    for input in [
        "http::tcp//127.0.0.1:8765/page-a.html",
        "https::tor//example.com/",
        "https+tor://example.com/",
        "file:///tmp/page.html",
        "http::unix///tmp/app.sock/api",
        "http::pipe///tmp/rigging-pipe/api",
    ] {
        let url = ServoUrl::parse(input).unwrap();
        assert!(
            !url.as_str().contains("extended.rigging.invalid"),
            "{input} stored {}",
            url.as_str()
        );
        assert!(!url.as_str().is_empty());
    }

    let pinned = ServoUrl::parse("https::tor//example.com/").unwrap();
    assert_eq!(pinned.as_str(), "https::tor//example.com/");
    assert_eq!(pinned.scheme(), "https");
    assert_eq!(pinned.parsed().egress.as_deref(), Some("tor"));
    assert_eq!(
        pinned.as_url().map(|url| url.as_str()),
        Some("https://example.com/")
    );

    let socket = std::env::temp_dir().join(format!("servo-unix-view-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let hosted = ServoUrl::parse(&format!(
        "http::unix//web-platform.test:8000{}/js/builtins/Math.max.html",
        socket.display()
    ))
    .unwrap();
    assert_eq!(
        hosted.as_str(),
        format!(
            "http::unix//web-platform.test:8000{}/js/builtins/Math.max.html",
            socket.display()
        )
    );
    assert_eq!(
        hosted.standard_str(),
        "http://web-platform.test:8000/js/builtins/Math.max.html"
    );
    assert_eq!(hosted.path(), "/js/builtins/Math.max.html");
    assert_eq!(
        hosted.as_url().map(|url| url.as_str()),
        Some("http://web-platform.test:8000/js/builtins/Math.max.html")
    );
    let _ = std::fs::remove_file(&socket);

    let pipe = std::env::temp_dir().join(format!("servo-pipe-view-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&pipe);
    let _pipe_listener = std::os::unix::net::UnixListener::bind(&pipe).unwrap();
    let hosted_pipe = ServoUrl::parse(&format!(
        "http::pipe//web-platform.test:8000{}/js/builtins/Math.max.html",
        pipe.display()
    ))
    .unwrap();
    assert_eq!(
        hosted_pipe.as_str(),
        format!(
            "http::pipe//web-platform.test:8000{}/js/builtins/Math.max.html",
            pipe.display()
        )
    );
    assert_eq!(
        hosted_pipe.standard_str(),
        "http://web-platform.test:8000/js/builtins/Math.max.html"
    );
    assert_eq!(hosted_pipe.path(), "/js/builtins/Math.max.html");
    let _ = std::fs::remove_file(&pipe);

    let alias = ServoUrl::parse("https+tor://example.com/").unwrap();
    assert_eq!(alias.as_str(), "https::tor//example.com/");
    assert_eq!(alias.scheme(), "https");
    assert_eq!(alias.parsed().egress.as_deref(), Some("tor"));

    let standard = ServoUrl::parse("https://example.com/").unwrap();
    assert_eq!(standard.as_str(), "https://example.com/");
    assert_eq!(standard.parsed().egress, None);

    let blank = ServoUrl::parse("about:blank").unwrap();
    assert_eq!(blank.as_str(), "about:blank");
}

#[test]
fn relative_join_keeps_or_omits_a_stored_pin() {
    let pinned = ServoUrl::parse("http::tcp//127.0.0.1:8765/page-a.html").unwrap();
    let joined = pinned.join("page-b.html").unwrap();
    assert_eq!(joined.as_str(), "http::tcp//127.0.0.1:8765/page-b.html");

    let standard = ServoUrl::parse("https://example.com/dir/page").unwrap();
    let relative = standard.join("page-b.html").unwrap();
    assert_eq!(relative.as_str(), "https://example.com/dir/page-b.html");
    assert_eq!(relative.parsed().egress, None);

    let mut fragment = ServoUrl::parse("https::tor//example.com/path").unwrap();
    fragment.set_fragment(Some("top"));
    assert_eq!(fragment.as_str(), "https::tor//example.com/path#top");
}
