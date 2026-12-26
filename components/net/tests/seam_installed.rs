/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! An installed embedder hook receives the request and reports the egress peer.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use content_security_policy as csp;
use net::fetch::cors_cache::CorsCache;
use net::fetch::methods::{self, FetchContext};
use net::filemanager_thread::FileManager;
use net::network_hook::{self, DataRequest, DataResponse, Network, ParsedUrl, Peer};
use net::protocols::ProtocolRegistry;
use net::request_interceptor::RequestInterceptor;
use net::test_util::create_generic_embedder_proxy;
use net_traits::FetchTaskTarget;
use net_traits::blob_url_store::{BlobTokenCommunicator, UrlWithBlobClaim};
use net_traits::filemanager_thread::FileTokenCheck;
use net_traits::request::{Destination, Referrer, Request, RequestBuilder, RequestMode};
use net_traits::response::Response;
use parking_lot::RwLock;
use rustc_hash::FxHashMap;
use servo_base::id::TEST_WEBVIEW_ID;
use servo_url::{ExtendedUrl, ExtendedUrlParser, ServoUrl};
use tokio::sync::Mutex as TokioMutex;

struct Collector {
    sender: Option<tokio::sync::oneshot::Sender<Response>>,
}

impl FetchTaskTarget for Collector {
    fn process_request_body(&mut self, _: &Request) {}
    fn process_response(&mut self, _: &Request, _: &Response) {}
    fn process_response_chunk(&mut self, _: &Request, _: bytes::Bytes) {}
    fn process_response_eof(&mut self, _: &Request, response: &Response) {
        let _ = self.sender.take().unwrap().send(response.clone());
    }
    fn process_csp_violations(&mut self, _: &Request, _: Vec<csp::Violation>) {}
    fn process_response_length_hint(&mut self, _: &Request, _: usize) {}
}

struct Parser;

impl ExtendedUrlParser for Parser {
    fn parse(&self, input: &str) -> Option<ExtendedUrl> {
        let url = url::Url::parse(input).ok()?;
        Some(ExtendedUrl {
            original: input.to_string(),
            scheme: url.scheme().to_string(),
            host: url.host_str().map(str::to_string),
            port: url.port(),
            path: url.path().to_string(),
            query: url.query().map(str::to_string),
            fragment: url.fragment().map(str::to_string),
        })
    }

    fn join(&self, base: &str, input: &str) -> Option<ExtendedUrl> {
        let base = url::Url::parse(base).ok()?;
        self.parse(base.join(input).ok()?.as_str())
    }
}

struct RecordingNetwork {
    seen: Mutex<Vec<DataRequest>>,
}

impl Network for RecordingNetwork {
    fn fetch(
        &self,
        request: DataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>> {
        Box::pin(async move {
            let parsed = request.parsed_url.clone();
            self.seen.lock().unwrap().push(request);
            Ok(DataResponse {
                url: parsed.original,
                status: 200,
                headers: vec![("Content-Type".into(), b"text/plain".to_vec())],
                body: b"hook".to_vec(),
                peer: Peer {
                    remote_name: parsed.host.clone(),
                    port: parsed.port.or(Some(80)),
                    ..Peer::absent()
                },
            })
        })
    }

    fn read_file(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>> {
        Box::pin(async move {
            Ok(DataResponse {
                url: url.clone(),
                status: 200,
                headers: vec![],
                body: b"file-hook".to_vec(),
                peer: Peer {
                    remote_name: Some(url),
                    ..Peer::absent()
                },
            })
        })
    }

    fn open_websocket(
        &self,
        request: DataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>> {
        Box::pin(async move {
            self.seen.lock().unwrap().push(request);
            Err("embedder refused the WebSocket".into())
        })
    }
}

fn fetch_context() -> FetchContext {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let sender = create_generic_embedder_proxy();
    let override_manager = net::connector::CertificateErrorOverrideManager::new();
    FetchContext {
        state: Arc::new(net::http_loader::HttpState {
            hsts_list: RwLock::new(net::hsts::HstsList::default()),
            cookie_jar: RwLock::new(net::cookie_storage::CookieStorage::new(150)),
            auth_cache: RwLock::new(net::resource_thread::AuthCache::default()),
            cors_cache: RwLock::new(CorsCache::default()),
            history_states: RwLock::new(FxHashMap::default()),
            http_cache: net::http_cache::HttpCache::new(
                net::http_cache::HttpCacheAssignment::Public,
            ),
            client: net::connector::create_http_client(net::connector::create_tls_config(
                net::connector::CACertificates::Default,
                false,
                override_manager.clone(),
            )),
            unix_client: None,
            tor_manager: Arc::new(net::tor_connector::TorManager::new()),
            override_manager,
            embedder_proxy: sender.clone(),
        }),
        user_agent: "seam-installed".into(),
        devtools_chan: None,
        filemanager: FileManager::new(sender.clone(), BlobTokenCommunicator::stub_for_testing()),
        file_token: FileTokenCheck::NotRequired,
        request_interceptor: Arc::new(TokioMutex::new(RequestInterceptor::new(sender))),
        cancellation_listener: Arc::new(Default::default()),
        protocols: Arc::new(ProtocolRegistry::with_internal_protocols()),
        websocket_chan: None,
        ca_certificates: net::connector::CACertificates::Default,
        ignore_certificate_errors: false,
        preloaded_resources: Default::default(),
        in_flight_keep_alive_records: Default::default(),
    }
}

fn fetch(request: Request) -> Response {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let mut target = Collector {
        sender: Some(sender),
    };
    let mut context = fetch_context();
    net::async_runtime::spawn_blocking_task(async move {
        methods::fetch(request, &mut target, &mut context).await;
        receiver.await.unwrap()
    })
}

#[test]
fn installed_hook_receives_the_parsed_url_and_reports_the_egress_peer() {
    servo_url::install_extended_url_parser(Arc::new(Parser)).unwrap();
    let network = Arc::new(RecordingNetwork {
        seen: Mutex::new(Vec::new()),
    });
    network_hook::install(network.clone()).unwrap();

    let url = ServoUrl::parse("https://example.test:8080/path?q=1#frag").unwrap();
    let mut request = RequestBuilder::new(
        Some(TEST_WEBVIEW_ID),
        UrlWithBlobClaim::new(url.clone(), None),
        Referrer::NoReferrer,
    )
    .destination(Destination::Document)
    .origin(url.origin())
    .policy_container(Default::default())
    .build();
    request.mode = RequestMode::Navigate;

    let response = fetch(request.clone());
    assert!(!response.is_network_error());
    let actual = response.actual_response();
    match &*actual.body.lock() {
        net_traits::response::ResponseBody::Done(body) => assert_eq!(body, b"hook"),
        other => panic!("expected a finished body, got {other:?}"),
    }
    assert_eq!(actual.peer.remote_name.as_deref(), Some("example.test"));
    assert_eq!(actual.peer.ip, None);
    assert_eq!(actual.peer.port, Some(8080));

    let seen = network.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].url, "https://example.test:8080/path?q=1#frag");
    assert_eq!(
        seen[0].parsed_url,
        ParsedUrl {
            original: "https://example.test:8080/path?q=1#frag".into(),
            scheme: "https".into(),
            host: Some("example.test".into()),
            port: Some(8080),
            path: "/path".into(),
            query: Some("q=1".into()),
            fragment: Some("frag".into()),
        }
    );
    drop(seen);

    let again = fetch(request.clone());
    assert!(!again.is_network_error());
    assert_eq!(network.seen.lock().unwrap().len(), 2);

    let ws_url = ServoUrl::parse("https://example.test:8080/socket").unwrap();
    let mut ws = RequestBuilder::new(
        Some(TEST_WEBVIEW_ID),
        UrlWithBlobClaim::new(ws_url.clone(), None),
        Referrer::NoReferrer,
    )
    .origin(ws_url.origin())
    .policy_container(Default::default())
    .build();
    ws.mode = RequestMode::WebSocket {
        protocols: vec![],
        original_url: ws_url,
    };
    let ws_response = fetch(ws);
    assert!(ws_response.is_network_error());
    let seen = network.seen.lock().unwrap();
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[2].parsed_url.scheme, "https");
    assert_eq!(seen[2].parsed_url.path, "/socket");
    assert!(!net_traits::transport_policy::webrtc_allowed());
}
