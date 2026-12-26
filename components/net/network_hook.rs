/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder network hook.
//!
//! When a [`Network`] is installed, HTTP, HTTPS, and file loads ask the
//! embedder for bytes. Servo keeps CORS, cookies, and redirect following.
//! Standalone Servo leaves the hook empty and keeps its own loaders.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};

use http::header::{HeaderName, HeaderValue};
use net_traits::http_status::HttpStatus;
use net_traits::request::Request;
use net_traits::response::{Response, ResponseBody};
use net_traits::{NetworkError, ResourceFetchTiming};
use servo_url::ServoUrl;

/// Request the embedder must satisfy.
#[derive(Clone, Debug)]
pub struct DataRequest {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, Vec<u8>)>,
    pub body: Vec<u8>,
}

/// Response the embedder returns. Redirects are one hop.
#[derive(Clone, Debug)]
pub struct DataResponse {
    pub url: String,
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    pub body: Vec<u8>,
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
}

static NETWORK: OnceLock<Arc<dyn Network>> = OnceLock::new();

/// Install the process network. A second install is refused.
pub fn install(network: Arc<dyn Network>) -> Result<(), &'static str> {
    NETWORK
        .set(network)
        .map_err(|_| "embedder network is already installed")
}

/// The installed network, if any.
pub fn installed() -> Option<Arc<dyn Network>> {
    NETWORK.get().cloned()
}

/// Ask the embedder for one HTTP hop and turn the bytes into a Servo response.
pub async fn fetch_response(request: &Request) -> Response {
    let Some(network) = installed() else {
        return Response::network_error(NetworkError::HttpError(
            "embedder network is not installed".into(),
        ));
    };
    if request.body.is_some() && request.method != http::Method::GET && request.method != http::Method::HEAD
    {
        return Response::network_error(NetworkError::HttpError(
            "embedder network does not yet accept a request body".into(),
        ));
    }
    let headers = request
        .headers
        .iter()
        .map(|(name, value)| (name.as_str().to_string(), value.as_bytes().to_vec()))
        .collect();
    let job = DataRequest {
        url: request.current_url().as_str().to_string(),
        method: request.method.as_str().to_string(),
        headers,
        body: Vec::new(),
    };
    match network.fetch(job).await {
        Ok(data) => response_from_data(request, data),
        Err(error) => Response::network_error(NetworkError::HttpError(error)),
    }
}

/// Ask the embedder for a `file:` URL.
pub async fn file_response(request: &Request) -> Response {
    let Some(network) = installed() else {
        return Response::network_error(NetworkError::HttpError(
            "embedder network is not installed".into(),
        ));
    };
    match network
        .read_file(request.current_url().as_str().to_string())
        .await
    {
        Ok(data) => response_from_data(request, data),
        Err(error) => Response::network_error(NetworkError::ResourceLoadError(error)),
    }
}

fn response_from_data(request: &Request, data: DataResponse) -> Response {
    let url = ServoUrl::parse(&data.url).unwrap_or_else(|_| request.current_url());
    let mut response = Response::new(url, ResourceFetchTiming::new(request.timing_type()));
    response.status = HttpStatus::new_raw(data.status, Vec::new());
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
    response
}
