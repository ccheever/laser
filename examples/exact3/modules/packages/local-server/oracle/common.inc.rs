fn path_code(r: Result<String, LocalServerError>) -> u32 {
    match r {
        Ok(_) => 0,
        Err(LocalServerError::InvalidArgument(e)) if e.ends_with("must begin with '/'") => 1,
        Err(LocalServerError::InvalidArgument(e))
            if e.ends_with("must not contain '..' segments") =>
        {
            2
        }
        Err(LocalServerError::InvalidArgument(e))
            if e.ends_with("outside RFC 3986 path characters") =>
        {
            3
        }
        Err(LocalServerError::InvalidArgument(e)) if e.starts_with("redirect URI may reach") => 4,
        e => panic!("{e:?}"),
    }
}
fn map_bytes(map: std::collections::BTreeMap<String, String>) -> Vec<u8> {
    let mut buf = vec![];
    for (k, v) in map {
        for text in [k, v] {
            buf.extend((text.len() as u32).to_le_bytes());
            buf.extend(text.as_bytes())
        }
    }
    buf
}
// Copied verbatim into the scratch harness so private parser results
// can also be compared on inputs that cannot arrive through TcpStream.
mod reference {
    use super::*;
    use cb::{host_is_loopback, parse_query_params, OAuthCallbackHit};
    use ls::{callback, LoopbackHttpRequest};
    use std::collections::BTreeMap;
    use ls::wake::Ready;
    include!("private.inc");
    pub fn readiness(listener: bool, wake: bool) -> u32 {
        match ready(listener, wake) {
            None => 0,
            Some(Ready::Listener) => 1,
            Some(Ready::Woken) => 2,
        }
    }
    pub fn answer(head: &[u8], path: &str, nonce: &str, used: bool) -> String {
        let rule = CallbackRule {
            path: path.into(),
            expected_state: nonce.into(),
            port: 8123,
        };
        let (status, reason, body) = evaluate_request(head, &rule, used).err().unwrap_or((
            200,
            "OK",
            "Authentication complete. You may close this window.",
        ));
        format!("HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",body.len())
    }
    pub fn general(head: &[u8]) -> (u32, String, String, Vec<u8>) {
        let result = std::str::from_utf8(head)
            .map_err(|_| LocalServerError::Io("invalid UTF-8 HTTP request".into()))
            .and_then(|s| parse_http_head(s, 8123));
        let LocalServerError::Io(e) = (match result {
            Ok(r) => return (0, r.method, r.target, map_bytes(r.headers)),
            Err(e) => e,
        }) else {
            unreachable!()
        };
        let n = match e.as_str() {
            "invalid UTF-8 HTTP request" => 1,
            "invalid HTTP request line" => 2,
            "malformed HTTP header line" => 3,
            "missing Host header" => 4,
            "Host header is not this loopback listener" => 5,
            "duplicate Host header" => 6,
            "missing HTTP method" => 13,
            "missing HTTP target" => 14,
            _ => panic!("{e}"),
        };
        (n, String::new(), String::new(), vec![])
    }
}
