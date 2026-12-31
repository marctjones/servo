/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder network hook.
//!
//! HTTP, HTTPS, and file loads ask the embedder for bytes. Servo keeps CORS,
//! cookies, and redirect following. A load fails when the embedder parser or
//! network is absent. Servo does not fall back to its own HTTP, TLS, dials,
//! DNS, or file reads.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};

use http::header::{HeaderName, HeaderValue};
use ipc_channel::ipc;
use ipc_channel::router::ROUTER;
use net_traits::http_status::HttpStatus;
use net_traits::request::{BodyChunkRequest, BodyChunkResponse, Request};
use net_traits::response::{Response, ResponseBody};
use net_traits::{NetworkError, ResourceFetchTiming};
use servo_url::ServoUrl;
use tokio::sync::oneshot;

pub use rigging_contract::{
    DataRequest, DataResponse, DirectoryEntry, DirectoryListing, ParsedUrl, Peer, UdpBind,
    UdpBindRequest,
};

/// Build the parsed URL the embedder receives for `url`.
///
/// The installed parser is the only parser. A URL it rejects is not
/// rebuilt from Servo's own URL fields.
pub fn parsed_url_from_servo_url(url: &ServoUrl) -> Option<ParsedUrl> {
    let parsed = servo_url::parse_with_embedder(url.as_str())?;
    Some(ParsedUrl {
        original: parsed.original,
        scheme: parsed.scheme,
        egress: None,
        username: None,
        password: None,
        host: parsed.host,
        port: parsed.port,
        path: parsed.path,
        query: parsed.query,
        fragment: parsed.fragment,
    })
}

fn peer_to_net(peer: Peer) -> net_traits::network_peer::Peer {
    net_traits::network_peer::Peer {
        local_name: peer.local_name,
        remote_name: peer.remote_name,
        ip: peer.ip,
        port: peer.port,
        unix_uid: peer.unix_uid,
        unix_gid: peer.unix_gid,
        unix_pid: peer.unix_pid,
    }
}

/// Installed by the embedder before the first load.
pub trait Network: Send + Sync {
    fn fetch(
        &self,
        request: DataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>>;

    fn read_file(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>>;

    /// Open a WebSocket. The default refuses. Servo does not dial on its own.
    fn open_websocket(
        &self,
        request: DataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>> {
        Box::pin(async move {
            let _ = request;
            Err("embedder refused the WebSocket".into())
        })
    }

    /// List a directory. The default refuses. Servo does not read the directory.
    fn list_directory(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<DirectoryListing, String>> + Send + '_>> {
        Box::pin(async move {
            let _ = url;
            Err("embedder refused the directory listing".into())
        })
    }

    /// Bind UDP through the embedder. The default refuses.
    fn bind_udp(
        &self,
        request: UdpBindRequest,
    ) -> Pin<Box<dyn Future<Output = Result<UdpBind, String>> + Send + '_>> {
        Box::pin(async move {
            let _ = request;
            Err("UDP is off".into())
        })
    }

    /// Whether UDP may run. The default refuses.
    fn udp_allowed(&self) -> bool {
        false
    }

    /// Whether WebRTC may run. The default refuses.
    fn webrtc_allowed(&self) -> bool {
        false
    }
}

static NETWORK: OnceLock<Arc<dyn Network>> = OnceLock::new();

/// Install the process network. A second install is refused.
pub fn install(network: Arc<dyn Network>) -> Result<(), &'static str> {
    NETWORK
        .set(network)
        .map_err(|_| "embedder network is already installed")?;
    net_traits::network_gate::install(udp_gate, webrtc_gate);
    Ok(())
}

fn udp_gate() -> bool {
    installed().is_some_and(|network| network.udp_allowed())
}

fn webrtc_gate() -> bool {
    installed().is_some_and(|network| network.webrtc_allowed())
}

/// The installed network, if any.
pub fn installed() -> Option<Arc<dyn Network>> {
    NETWORK.get().cloned()
}

/// Whether the embedder parser and network are both installed.
pub fn hooks_ready() -> bool {
    installed().is_some() && servo_url::parser_installed()
}

fn missing_hook_error() -> NetworkError {
    if !servo_url::parser_installed() {
        NetworkError::HttpError("embedder URL parser is not installed".into())
    } else {
        NetworkError::HttpError("embedder network is not installed".into())
    }
}

/// Ask the embedder for one HTTP hop and turn the bytes into a Servo response.
pub async fn fetch_response(request: &Request) -> Response {
    if !hooks_ready() {
        return Response::network_error(missing_hook_error());
    }
    let Some(network) = installed() else {
        return Response::network_error(missing_hook_error());
    };
    let body = match collect_request_body(request).await {
        Ok(body) => body,
        Err(error) => return Response::network_error(NetworkError::HttpError(error)),
    };
    let headers = request
        .headers
        .iter()
        .map(|(name, value)| (name.as_str().to_string(), value.as_bytes().to_vec()))
        .collect();
    let Some(parsed_url) = parsed_url_from_servo_url(&request.current_url()) else {
        return Response::network_error(NetworkError::HttpError(
            "embedder URL parser rejected the request URL".into(),
        ));
    };
    let job = DataRequest {
        url: parsed_url.original.clone(),
        parsed_url,
        method: request.method.as_str().to_string(),
        headers,
        body,
    };
    match network.fetch(job).await {
        Ok(data) => response_from_data(request, data),
        Err(error) if error.starts_with("ssl:") => {
            Response::network_error(NetworkError::SslValidation(
                error.trim_start_matches("ssl:").trim().to_string(),
                Vec::new(),
            ))
        },
        Err(error) => Response::network_error(NetworkError::HttpError(error)),
    }
}

/// Ask the embedder for a `file:` URL.
pub async fn file_response(request: &Request) -> Response {
    if !hooks_ready() {
        return Response::network_error(missing_hook_error());
    }
    let Some(network) = installed() else {
        return Response::network_error(missing_hook_error());
    };
    let Some(parsed_url) = parsed_url_from_servo_url(&request.current_url()) else {
        return Response::network_error(NetworkError::ResourceLoadError(
            "embedder URL parser rejected the file URL".into(),
        ));
    };
    match network.read_file(parsed_url.original).await {
        Ok(data) => response_from_data(request, data),
        Err(error) => Response::network_error(NetworkError::ResourceLoadError(error)),
    }
}

fn response_from_data(request: &Request, data: DataResponse) -> Response {
    let url = ServoUrl::parse(&data.url).unwrap_or_else(|_| request.current_url());
    let mut response = Response::new(url, ResourceFetchTiming::new(request.timing_type()));
    let status = http::StatusCode::from_u16(data.status).unwrap_or(http::StatusCode::OK);
    let message = status.canonical_reason().unwrap_or("").as_bytes().to_vec();
    response.status = HttpStatus::new_raw(data.status, message);
    for (name, value) in data.headers {
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_bytes(&value),
        ) {
            response.headers.append(name, value);
        }
    }
    *response.body.lock() = ResponseBody::Done(data.body);
    response.url_list = request.url_list.iter().map(|url| url.url()).collect();
    // Report only the peer the egress returned. Do not invent IP or localhost.
    response.peer = peer_to_net(data.peer);
    response
}

async fn collect_request_body(request: &Request) -> Result<Vec<u8>, String> {
    let Some(body) = request.body.as_ref() else {
        return Ok(Vec::new());
    };
    if body.source_is_null() {
        return Ok(Vec::new());
    }
    let chunk_requester = body.clone_stream();
    let (body_chan, body_port) = ipc::channel().map_err(|error| error.to_string())?;
    {
        let mut lock = chunk_requester.lock();
        let Some(sender) = lock.as_mut() else {
            return Err("request body stream is closed".into());
        };
        sender
            .send(BodyChunkRequest::Connect(body_chan))
            .map_err(|error| error.to_string())?;
        sender
            .send(BodyChunkRequest::Chunk)
            .map_err(|error| error.to_string())?;
    }

    let (done_tx, done_rx) = oneshot::channel();
    let done_tx = Arc::new(Mutex::new(Some(done_tx)));
    let collected = Arc::new(Mutex::new(Vec::new()));
    let collected_for_route = collected.clone();
    let chunk_requester_for_route = chunk_requester.clone();
    ROUTER.add_typed_route(
        body_port,
        Box::new(move |message| {
            let finish = |result: Result<Vec<u8>, String>| {
                if let Some(sender) = done_tx.lock().expect("body done").take() {
                    let _ = sender.send(result);
                }
            };
            match message {
                Ok(BodyChunkResponse::Chunk(bytes)) => {
                    collected_for_route
                        .lock()
                        .expect("body bytes")
                        .extend_from_slice(&bytes);
                    let mut lock = chunk_requester_for_route.lock();
                    if let Some(sender) = lock.as_mut() {
                        if sender.send(BodyChunkRequest::Chunk).is_err() {
                            finish(Err("request body stream closed while reading".into()));
                        }
                    } else {
                        finish(Err("request body stream is closed".into()));
                    }
                },
                Ok(BodyChunkResponse::Done) => {
                    let bytes = collected_for_route.lock().expect("body bytes").clone();
                    finish(Ok(bytes));
                },
                Ok(BodyChunkResponse::Error) | Err(_) => {
                    finish(Err("request body stream failed".into()));
                },
            }
        }),
    );
    done_rx
        .await
        .map_err(|_| "request body stream ended".to_string())?
}

/// Ask the embedder to open a WebSocket. Servo does not dial.
pub async fn open_websocket(request: &Request) -> Response {
    if !hooks_ready() {
        return Response::network_error(missing_hook_error());
    }
    let Some(network) = installed() else {
        return Response::network_error(missing_hook_error());
    };
    let Some(parsed_url) = parsed_url_from_servo_url(&request.current_url()) else {
        return Response::network_error(NetworkError::HttpError(
            "embedder URL parser rejected the request URL".into(),
        ));
    };
    let job = DataRequest {
        url: parsed_url.original.clone(),
        parsed_url,
        method: request.method.as_str().to_string(),
        headers: request
            .headers
            .iter()
            .map(|(name, value)| (name.as_str().to_string(), value.as_bytes().to_vec()))
            .collect(),
        body: Vec::new(),
    };
    match network.open_websocket(job).await {
        Ok(data) => response_from_data(request, data),
        Err(error) => Response::network_error(NetworkError::WebsocketConnectionFailure(error)),
    }
}

/// Ask the embedder to list a directory. Servo does not read the directory.
pub async fn list_directory(url: &str) -> Result<DirectoryListing, String> {
    if !hooks_ready() {
        return Err(missing_hook_error_text());
    }
    let Some(network) = installed() else {
        return Err(missing_hook_error_text());
    };
    network.list_directory(url.to_string()).await
}

/// Ask the embedder to bind UDP. Refused while UDP is off.
pub async fn bind_udp(request: UdpBindRequest) -> Result<UdpBind, String> {
    if !udp_gate() {
        return Err("UDP is off".into());
    }
    let Some(network) = installed() else {
        return Err("embedder network is not installed".into());
    };
    network.bind_udp(request).await
}

fn missing_hook_error_text() -> String {
    if !servo_url::parser_installed() {
        "embedder URL parser is not installed".into()
    } else {
        "embedder network is not installed".into()
    }
}

/// Read a local path through the embedder. Servo does not open the path.
pub async fn read_path(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| error.to_string())?
            .join(path)
    };
    let url = ServoUrl::from_file_path(&path).map_err(|_| "path is not a file URL".to_string())?;
    let response = file_response_for_url(&url).await;
    if response.is_network_error() {
        return Err(response
            .get_network_error()
            .map(|error| format!("{error:?}"))
            .unwrap_or_else(|| "embedder file read failed".into()));
    }
    match &*response.body.lock() {
        ResponseBody::Done(body) => Ok(body.clone()),
        _ => Err("embedder file read did not finish".into()),
    }
}

async fn file_response_for_url(url: &ServoUrl) -> Response {
    if !hooks_ready() {
        return Response::network_error(missing_hook_error());
    }
    let Some(network) = installed() else {
        return Response::network_error(missing_hook_error());
    };
    let Some(parsed_url) = parsed_url_from_servo_url(url) else {
        return Response::network_error(NetworkError::ResourceLoadError(
            "embedder URL parser rejected the file URL".into(),
        ));
    };
    match network.read_file(parsed_url.original).await {
        Ok(data) => {
            let mut response = Response::new(
                url.clone(),
                ResourceFetchTiming::new(net_traits::ResourceTimingType::None),
            );
            response.peer = peer_to_net(data.peer);
            *response.body.lock() = ResponseBody::Done(data.body);
            response
        },
        Err(error) => Response::network_error(NetworkError::ResourceLoadError(error)),
    }
}
