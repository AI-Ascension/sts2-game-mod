// SPDX-License-Identifier: MIT

use sts2_game_mod_http_adapter::{HttpAdapter, HttpMethod, HttpPort, HttpRequest, HttpResponse};

#[derive(Debug, Default)]
struct RecordingPort {
    calls: Vec<(HttpMethod, String, Vec<u8>)>,
}

impl HttpPort for RecordingPort {
    fn dispatch(&mut self, request: HttpRequest<'_>) -> HttpResponse {
        self.calls.push((
            request.method(),
            request.path().to_owned(),
            request.body().to_vec(),
        ));
        HttpResponse::new(202, [])
    }
}

#[test]
fn accepts_request_at_limit_and_delegates_once() {
    let mut adapter = HttpAdapter::new(RecordingPort::default(), 3);
    let response = adapter.handle(HttpRequest::new(HttpMethod::Post, "/opaque", &[1, 2, 3]));
    assert_eq!(response.status(), 202);
    let port = adapter.into_port();
    assert_eq!(
        port.calls,
        vec![(HttpMethod::Post, String::from("/opaque"), vec![1, 2, 3])]
    );
}

#[test]
fn rejects_oversized_request_before_host_port() {
    let mut adapter = HttpAdapter::new(RecordingPort::default(), 2);
    let response = adapter.handle(HttpRequest::new(HttpMethod::Post, "/opaque", &[1, 2, 3]));
    assert_eq!(response.status(), 413);
    let port = adapter.into_port();
    assert!(port.calls.is_empty());
}
