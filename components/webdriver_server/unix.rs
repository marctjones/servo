/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! WebDriver HTTP on a Unix listener owned by the embedder.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use http::Method;
use log::{error, warn};
use webdriver::Parameters;
use webdriver::command::WebDriverMessage;
use webdriver::error::{ErrorStatus, WebDriverError, WebDriverResult};
use webdriver::httpapi::{Route, standard_routes};
use webdriver::response::{CloseWindowResponse, WebDriverResponse};
use webdriver::server::{Session, SessionTeardownKind, WebDriverHandler};

use crate::{Handler, ServoExtensionRoute};

enum DispatchMessage {
    Handle(
        WebDriverMessage<ServoExtensionRoute>,
        Sender<WebDriverResult<WebDriverResponse>>,
    ),
}

struct Dispatcher {
    handler: Handler,
    session: Option<Session>,
}

impl Dispatcher {
    fn run(mut self, messages: Receiver<DispatchMessage>) {
        while let Ok(DispatchMessage::Handle(message, reply)) = messages.recv() {
            let response = match self.check_session(&message) {
                Ok(()) => self.handler.handle_command(&self.session, message),
                Err(error) => Err(error),
            };
            match &response {
                Ok(WebDriverResponse::NewSession(new_session)) => {
                    self.session = Some(Session {
                        id: new_session.session_id.clone(),
                    });
                },
                Ok(WebDriverResponse::CloseWindow(CloseWindowResponse(handles)))
                    if handles.is_empty() =>
                {
                    self.teardown(SessionTeardownKind::NotDeleted);
                },
                Ok(WebDriverResponse::DeleteSession) => {
                    self.teardown(SessionTeardownKind::Deleted);
                },
                Err(error) if error.delete_session => {
                    self.teardown(SessionTeardownKind::NotDeleted);
                },
                _ => {},
            }
            let _ = reply.send(response);
        }
        self.teardown(SessionTeardownKind::NotDeleted);
    }

    fn teardown(&mut self, kind: SessionTeardownKind) {
        if kind == SessionTeardownKind::NotDeleted && self.session.is_some() {
            let delete = WebDriverMessage {
                session_id: self.session.as_ref().map(|session| session.id.clone()),
                command: webdriver::command::WebDriverCommand::DeleteSession,
            };
            let _ = self.handler.handle_command(&self.session, delete);
        }
        self.handler.teardown_session(kind);
        self.session = None;
    }

    fn check_session(
        &self,
        message: &WebDriverMessage<ServoExtensionRoute>,
    ) -> WebDriverResult<()> {
        match &message.session_id {
            Some(message_id) => match &self.session {
                Some(existing) if existing.id != *message_id => Err(WebDriverError::new(
                    ErrorStatus::InvalidSessionId,
                    "unexpected session id",
                )),
                Some(_) | None => Ok(()),
            },
            None => match &self.session {
                Some(_) => match message.command {
                    webdriver::command::WebDriverCommand::Status => Ok(()),
                    webdriver::command::WebDriverCommand::NewSession(_) => {
                        Err(WebDriverError::new(
                            ErrorStatus::SessionNotCreated,
                            "Session is already started",
                        ))
                    },
                    _ => Err(WebDriverError::new(
                        ErrorStatus::UnknownError,
                        "command with no session",
                    )),
                },
                None => match message.command {
                    webdriver::command::WebDriverCommand::NewSession(_)
                    | webdriver::command::WebDriverCommand::Status => Ok(()),
                    _ => Err(WebDriverError::new(
                        ErrorStatus::InvalidSessionId,
                        "Tried to run a command before creating a session",
                    )),
                },
            },
        }
    }
}

pub(crate) fn start(
    listener: UnixListener,
    handler: Handler,
    extension_routes: Vec<(Method, &'static str, ServoExtensionRoute)>,
) {
    let (sender, receiver) = channel();
    thread::Builder::new()
        .name("WebDriverUnixDispatcher".to_owned())
        .spawn(move || {
            Dispatcher {
                handler,
                session: None,
            }
            .run(receiver)
        })
        .expect("WebDriver dispatcher thread");

    thread::Builder::new()
        .name("WebDriverUnixServer".to_owned())
        .spawn(move || {
            for incoming in listener.incoming() {
                match incoming {
                    Ok(stream) => {
                        let sender = sender.clone();
                        let routes = extension_routes.clone();
                        thread::spawn(move || {
                            if let Err(error) = serve_connection(stream, &sender, &routes) {
                                warn!("WebDriver Unix connection ended: {error}");
                            }
                        });
                    },
                    Err(error) => {
                        error!("WebDriver Unix accept failed: {error}");
                        break;
                    },
                }
            }
        })
        .expect("WebDriver Unix server thread");
}

fn serve_connection(
    mut stream: UnixStream,
    sender: &Sender<DispatchMessage>,
    extension_routes: &[(Method, &'static str, ServoExtensionRoute)],
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;
    stream.set_write_timeout(Some(Duration::from_secs(120)))?;
    loop {
        let Some(request) = read_request(&mut stream)? else {
            return Ok(());
        };
        let close = request.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("connection") && value.eq_ignore_ascii_case("close")
        });
        let (status, body) = handle_request(&request, sender, extension_routes);
        write_response(&mut stream, status, &body, close)?;
        if close {
            return Ok(());
        }
    }
}

struct HttpRequest {
    method: Method,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn read_request(stream: &mut UnixStream) -> std::io::Result<Option<HttpRequest>> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 2048];
    let header_end = loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            if buffer.is_empty() {
                return Ok(None);
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "connection closed mid-request",
            ));
        }
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(index) = find_header_end(&buffer) {
            break index;
        }
        if buffer.len() > 1024 * 1024 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "headers too large",
            ));
        }
    };

    let mut headers = [httparse::EMPTY_HEADER; 64];
    let mut parsed = httparse::Request::new(&mut headers);
    let status = parsed
        .parse(&buffer[..header_end])
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error.to_string()))?;
    if !status.is_complete() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "incomplete request",
        ));
    }

    let method = Method::from_bytes(parsed.method.unwrap_or("").as_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error.to_string()))?;
    let raw_path = parsed.path.unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or(raw_path).to_owned();
    let header_pairs = parsed
        .headers
        .iter()
        .map(|header| {
            (
                header.name.to_owned(),
                String::from_utf8_lossy(header.value).into_owned(),
            )
        })
        .collect::<Vec<_>>();
    let content_length = header_pairs
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);

    let mut body = buffer[header_end..].to_vec();
    while body.len() < content_length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "connection closed mid-body",
            ));
        }
        body.extend_from_slice(&chunk[..read]);
    }
    body.truncate(content_length);
    let body = String::from_utf8(body)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error.to_string()))?;

    Ok(Some(HttpRequest {
        method,
        path,
        headers: header_pairs,
        body,
    }))
}

fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|index| index + 4)
}

fn handle_request(
    request: &HttpRequest,
    sender: &Sender<DispatchMessage>,
    extension_routes: &[(Method, &'static str, ServoExtensionRoute)],
) -> (u16, String) {
    if request.method == Method::HEAD {
        return (200, String::new());
    }

    let Some((route, params)) = match_route(&request.method, &request.path, extension_routes)
    else {
        let error = WebDriverError::new(ErrorStatus::UnknownCommand, "Unknown command");
        return (
            error.http_status().as_u16(),
            serde_json::to_string(&error).unwrap(),
        );
    };

    let message = match WebDriverMessage::from_http(
        route,
        &params,
        &request.body,
        request.method == Method::POST,
    ) {
        Ok(message) => message,
        Err(error) => {
            return (
                error.http_status().as_u16(),
                serde_json::to_string(&error).unwrap(),
            );
        },
    };

    let (reply_sender, reply_receiver) = channel();
    if sender
        .send(DispatchMessage::Handle(message, reply_sender))
        .is_err()
    {
        let error = WebDriverError::new(ErrorStatus::UnknownError, "WebDriver dispatcher stopped");
        return (500, serde_json::to_string(&error).unwrap());
    }
    match reply_receiver.recv() {
        Ok(Ok(response)) => (200, serde_json::to_string(&response).unwrap()),
        Ok(Err(error)) => (
            error.http_status().as_u16(),
            serde_json::to_string(&error).unwrap(),
        ),
        Err(_) => {
            let error = WebDriverError::new(ErrorStatus::UnknownError, "WebDriver reply missing");
            (500, serde_json::to_string(&error).unwrap())
        },
    }
}

fn match_route(
    method: &Method,
    path: &str,
    extension_routes: &[(Method, &'static str, ServoExtensionRoute)],
) -> Option<(Route<ServoExtensionRoute>, Parameters)> {
    for (route_method, pattern, route) in standard_routes::<ServoExtensionRoute>() {
        if &route_method == method {
            if let Some(params) = match_pattern(pattern, path) {
                return Some((route, params));
            }
        }
    }
    for (route_method, pattern, route) in extension_routes {
        if route_method == method {
            if let Some(params) = match_pattern(pattern, path) {
                return Some((Route::Extension(route.clone()), params));
            }
        }
    }
    None
}

fn match_pattern(pattern: &str, path: &str) -> Option<Parameters> {
    let pattern_parts: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    let path_parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if pattern_parts.len() != path_parts.len() {
        return None;
    }
    let mut params = Parameters::new();
    for (pattern_part, path_part) in pattern_parts.iter().zip(path_parts.iter()) {
        if pattern_part.starts_with('{') && pattern_part.ends_with('}') {
            let name = &pattern_part[1..pattern_part.len() - 1];
            params.insert(name.to_owned(), (*path_part).to_owned());
        } else if pattern_part != path_part {
            return None;
        }
    }
    Some(params)
}

fn write_response(
    stream: &mut UnixStream,
    status: u16,
    body: &str,
    close: bool,
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Error",
    };
    let connection = if close { "close" } else { "keep-alive" };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-cache\r\nContent-Length: {}\r\nConnection: {connection}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;
    use std::time::Instant;

    use crossbeam_channel::unbounded;
    use embedder_traits::EventLoopWaker;
    use servo_config::prefs::Preferences;

    #[derive(Clone)]
    struct TestWaker;

    impl EventLoopWaker for TestWaker {
        fn wake(&self) {}
        fn clone_box(&self) -> Box<dyn EventLoopWaker> {
            Box::new(self.clone())
        }
    }

    #[test]
    fn status_route_matches() {
        let matched = match_route(&Method::GET, "/status", &crate::extension_routes());
        assert!(matched.is_some());
    }

    #[test]
    fn tcp_start_server_does_not_listen() {
        let (sender, _receiver) = unbounded();
        crate::start_server(0, sender, Box::new(TestWaker), Preferences::default());
        let refused = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = refused.local_addr().unwrap().port();
        drop(refused);
        crate::start_server(
            port,
            unbounded().0,
            Box::new(TestWaker),
            Preferences::default(),
        );
        assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
    }

    #[test]
    fn unix_status_returns_ready_payload() {
        let dir = tempfile_dir();
        let path = dir.join("webdriver.sock");
        let listener = UnixListener::bind(&path).expect("bind unix listener");
        let (sender, _receiver) = unbounded();
        crate::start_server_on_unix(
            listener,
            sender,
            Box::new(TestWaker),
            Preferences::default(),
        );

        let deadline = Instant::now() + Duration::from_secs(5);
        let mut last_error = String::new();
        while Instant::now() < deadline {
            match UnixStream::connect(&path) {
                Ok(mut stream) => {
                    stream
                        .write_all(
                            b"GET /status HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                        )
                        .unwrap();
                    let mut response = String::new();
                    stream.read_to_string(&mut response).unwrap();
                    assert!(
                        response.contains("\"ready\":true") || response.contains("\"ready\": true"),
                        "status response was: {response}"
                    );
                    assert!(response.contains("Ready for a new session"));
                    let _ = std::fs::remove_dir_all(&dir);
                    return;
                },
                Err(error) => {
                    last_error = error.to_string();
                    thread::sleep(Duration::from_millis(20));
                },
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        panic!("Unix WebDriver status did not become ready: {last_error}");
    }

    fn tempfile_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("servo-webdriver-unix-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
