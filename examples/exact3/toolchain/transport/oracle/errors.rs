use super::{driver, json, refuse, Refusal};
use std::io::{Error, ErrorKind::*};
include!("errors_reference.rs");

fn compare(
    kind: u32,
    linux: bool,
    file: bool,
    general: &str,
    display: &str,
    dirs: &[u8],
    a: Refusal,
) {
    use std::os::unix::ffi::OsStringExt;
    let mut reads = Vec::new();
    let b = driver::error_response(
        kind, linux, general, display, "object", "missing", |key| {
            reads.push(key.to_owned());
            match key {
                "SSL_CERT_FILE" => file.then(std::ffi::OsString::new),
                "SSL_CERT_DIR" => Some(std::ffi::OsString::from_vec(dirs.to_vec())),
                _ => panic!("unexpected variable {key}"),
            }
        },
    );
    if a.reason.starts_with("object: this machine's TLS trust store did not load:") {
        assert_eq!(reads, ["SSL_CERT_FILE", "SSL_CERT_DIR"]);
    } else {
        assert!(reads.is_empty());
    }
    let tag = match a.code {
        "missing" => 3,
        "toolchain.origin-truncated" => 7,
        "toolchain.origin-timeout" => 8,
        "toolchain.origin-tls" if a.remedy.is_some() => 21,
        "toolchain.origin-tls" => 9,
        "toolchain.origin-connection" => 19,
        "toolchain.origin-invalid" => 20,
        _ => unreachable!(),
    };
    assert_eq!(
        (a.code, &a.reason, &a.remedy),
        (b.code, &b.reason, &b.remedy)
    );
    println!(
        "{}",
        json!(["error", kind, linux, file, general, display, dirs, tag, a.reason, a.remedy])
    );
}
fn native(kind: u32, e: ureq::Error) {
    let a = map_error_ref(&e, "object", "missing");
    let b = driver::map_error(&e, "object", "missing");
    assert_eq!(
        (a.code, &a.reason, &a.remedy),
        (b.code, &b.reason, &b.remedy)
    );
    let display = match &e {
        ureq::Error::Rustls(t) => t.to_string(),
        _ => String::new(),
    };
    compare(kind, false, false, "", &display, b"", a)
}
pub fn cases() {
    use ureq::Error as U;
    native(0, U::Timeout(ureq::Timeout::Global));
    native(1, U::Tls("invalid"));
    native(2, U::Rustls(rustls::Error::General("fixture".into())));
    native(3, U::HostNotFound);
    native(4, U::ConnectionFailed);
    native(5, U::ConnectProxyFailed("proxy".into()));
    for (i, k) in [
        TimedOut,
        WouldBlock,
        ConnectionRefused,
        HostUnreachable,
        NetworkUnreachable,
        AddrNotAvailable,
        InvalidData,
        UnexpectedEof,
    ]
    .into_iter()
    .enumerate()
    {
        native(6 + i as u32, U::Io(Error::from(k)));
    }
    native(14, U::BodyStalled);
    native(15, U::Protocol(ureq_proto::Error::BodyContentAfterFinish));
    native(16, U::BadUri("bad".into()));
    native(17, U::StatusCode(500));
    for text in [
        "No CA certificates were loaded",
        "No CA certificates were loaded from bundle",
        "No CA certificates were loade",
        "other TLS client failure",
    ] {
        let error = rustls::Error::General(text.to_owned());
        for file in [false, true] {
            for paths in ["", ":", "::", "one", ":one::two:"] {
                let expected = linux_refusal(&error, "object", file, paths);
                compare(
                    2,
                    true,
                    file,
                    text,
                    &error.to_string(),
                    paths.as_bytes(),
                    expected,
                );
            }
        }
        let expected = platform_refusal(&error, "object");
        compare(2, false, false, text, &error.to_string(), b"", expected);
    }
}
