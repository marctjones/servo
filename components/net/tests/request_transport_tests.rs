/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Unit tests for Request transport fields

#[cfg(test)]
mod request_transport_tests {
    use http::Method;
    use net_traits::request::{Request, RequestBuilder, RequestId};
    use net_traits::transport::Transport;
    use servo_url::ServoUrl;

    fn test_url() -> ServoUrl {
        ServoUrl::parse("http://example.com/test").unwrap()
    }

    #[test]
    fn test_request_default_transport_is_tcp() {
        let url = test_url();
        let request = Request::new(
            RequestId::default(),
            net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()),
            None,
            net_traits::request::Referrer::NoReferrer,
            None,
            None,
        );

        assert_eq!(request.transport, Transport::Tcp);
        assert_eq!(request.unix_socket_path, None);
    }

    #[test]
    fn test_request_transport_can_be_set_to_unix() {
        let url = test_url();
        let mut request = Request::new(
            RequestId::default(),
            net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()),
            None,
            net_traits::request::Referrer::NoReferrer,
            None,
            None,
        );

        request.transport = Transport::Unix;
        request.unix_socket_path = Some("/tmp/test.sock".to_string());

        assert_eq!(request.transport, Transport::Unix);
        assert_eq!(request.unix_socket_path, Some("/tmp/test.sock".to_string()));
    }

    #[test]
    fn test_request_transport_quic() {
        let url = test_url();
        let mut request = Request::new(
            RequestId::default(),
            net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()),
            None,
            net_traits::request::Referrer::NoReferrer,
            None,
            None,
        );

        request.transport = Transport::Quic;
        assert_eq!(request.transport, Transport::Quic);
    }

    #[test]
    fn test_request_builder_default_transport() {
        let url = test_url();
        let request =
            RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer).build();

        assert_eq!(request.transport, Transport::Tcp);
        assert_eq!(request.unix_socket_path, None);
    }

    #[test]
    fn test_request_builder_with_unix_transport() {
        let url = test_url();
        let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
            .transport(Some(Transport::Unix))
            .unix_socket_path(Some("/var/run/app.sock".to_string()))
            .build();

        assert_eq!(request.transport, Transport::Unix);
        assert_eq!(
            request.unix_socket_path,
            Some("/var/run/app.sock".to_string())
        );
    }

    #[test]
    fn test_request_builder_with_tcp_transport() {
        let url = test_url();
        let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
            .transport(Some(Transport::Tcp))
            .build();

        assert_eq!(request.transport, Transport::Tcp);
        assert_eq!(request.unix_socket_path, None);
    }

    #[test]
    fn test_request_builder_transport_none_defaults_to_tcp() {
        let url = test_url();
        let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
            .transport(None)
            .build();

        assert_eq!(request.transport, Transport::Tcp);
    }

    #[test]
    fn test_request_builder_unix_socket_path_without_transport() {
        let url = test_url();
        // Setting socket path without transport should still work
        // (transport defaults to TCP, so path would be ignored in practice)
        let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
            .unix_socket_path(Some("/tmp/ignored.sock".to_string()))
            .build();

        assert_eq!(request.transport, Transport::Tcp);
        assert_eq!(
            request.unix_socket_path,
            Some("/tmp/ignored.sock".to_string())
        );
    }

    #[test]
    fn test_request_builder_various_socket_paths() {
        let test_paths = vec![
            "/tmp/test.sock",
            "/var/run/docker.sock",
            "/home/user/.local/share/app/server.socket",
            "relative/path/to/socket.sock",
            "/path with spaces/socket.sock",
        ];

        for path in test_paths {
            let url = test_url();
            let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
                .transport(Some(Transport::Unix))
                .unix_socket_path(Some(path.to_string()))
                .build();

            assert_eq!(request.transport, Transport::Unix);
            assert_eq!(
                request.unix_socket_path,
                Some(path.to_string()),
                "Failed for path: {}",
                path
            );
        }
    }

    #[test]
    fn test_request_builder_chain_all_options() {
        let url = test_url();
        let request =
            RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
                .method(Method::POST)
                .transport(Some(Transport::Unix))
                .unix_socket_path(Some("/tmp/chain-test.sock".to_string()))
                .build();

        assert_eq!(request.method, Method::POST);
        assert_eq!(request.transport, Transport::Unix);
        assert_eq!(
            request.unix_socket_path,
            Some("/tmp/chain-test.sock".to_string())
        );
    }

    #[test]
    fn test_transport_default_impl() {
        let transport: Transport = Default::default();
        assert_eq!(transport, Transport::Tcp);
    }

    #[test]
    fn test_transport_display() {
        assert_eq!(Transport::Tcp.to_string(), "tcp");
        assert_eq!(Transport::Unix.to_string(), "unix");
        assert_eq!(Transport::Quic.to_string(), "quic");
    }

    #[test]
    fn test_transport_from_str() {
        assert_eq!(Transport::from_str("tcp"), Some(Transport::Tcp));
        assert_eq!(Transport::from_str("unix"), Some(Transport::Unix));
        assert_eq!(Transport::from_str("uds"), Some(Transport::Unix));
        assert_eq!(Transport::from_str("ipc"), Some(Transport::Unix));
        assert_eq!(Transport::from_str("quic"), Some(Transport::Quic));
        assert_eq!(Transport::from_str("TCP"), Some(Transport::Tcp));
        assert_eq!(Transport::from_str("UNIX"), Some(Transport::Unix));
        assert_eq!(Transport::from_str("invalid"), None);
        assert_eq!(Transport::from_str(""), None);
    }

    #[test]
    fn test_transport_equality() {
        assert_eq!(Transport::Tcp, Transport::Tcp);
        assert_eq!(Transport::Unix, Transport::Unix);
        assert_eq!(Transport::Quic, Transport::Quic);
        assert_ne!(Transport::Tcp, Transport::Unix);
        assert_ne!(Transport::Unix, Transport::Quic);
        assert_ne!(Transport::Tcp, Transport::Quic);
    }

    #[test]
    fn test_transport_clone() {
        let t1 = Transport::Unix;
        let t2 = t1.clone();
        assert_eq!(t1, t2);
    }

    #[test]
    fn test_transport_debug() {
        let debug_str = format!("{:?}", Transport::Unix);
        assert_eq!(debug_str, "Unix");
    }

    #[test]
    fn test_request_builder_absolute_socket_path() {
        let url = test_url();
        let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
            .transport(Some(Transport::Unix))
            .unix_socket_path(Some("/var/run/docker.sock".to_string()))
            .build();

        assert_eq!(request.transport, Transport::Unix);
        assert!(request.unix_socket_path.as_ref().unwrap().starts_with("/"));
    }

    #[test]
    fn test_request_builder_relative_socket_path() {
        let url = test_url();
        let request = RequestBuilder::new(None, net_traits::blob_url_store::UrlWithBlobClaim::from_url_without_having_claimed_blob(url.clone()), net_traits::request::Referrer::NoReferrer)
            .transport(Some(Transport::Unix))
            .unix_socket_path(Some("relative/socket.sock".to_string()))
            .build();

        assert_eq!(request.transport, Transport::Unix);
        assert!(!request.unix_socket_path.as_ref().unwrap().starts_with("/"));
    }
}
