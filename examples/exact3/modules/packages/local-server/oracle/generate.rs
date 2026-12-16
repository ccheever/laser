// Compiled as a separate example linked to the unmodified package.
mod k {
    include!(env!("K_BINDINGS"));
}
use exact_pkg_local_server::{self as ls, callback as cb, LocalServerError};
use std::net::{IpAddr, SocketAddr};

include!("ffi_inputs.inc");
include!("stream.inc");
fn check_map(
    map: &std::collections::BTreeMap<String, String>,
    count: i64,
    buf: &[u8],
    rows: &[u32],
    s: &[u8],
) {
    assert_eq!(count, map.len() as i64, "{s:?}");
    for ((key, value), row) in map.iter().zip(rows.chunks_exact(3)) {
        assert_eq!(
            &buf[row[0] as usize..row[1] as usize],
            key.as_bytes(),
            "{s:?}"
        );
        assert_eq!(
            &buf[row[1] as usize..row[2] as usize],
            value.as_bytes(),
            "{s:?}"
        );
    }
}
fn check_path(path: &str, origin: u32, answer: Result<String, LocalServerError>, buf: &mut [u8]) {
    let code = k::ls_path(path.as_bytes(), origin).unwrap();
    assert_eq!(code, path_code(answer.clone()), "{path:?} {origin}");
    match answer {
        Ok(x) => assert_eq!(x, path),
        Err(LocalServerError::InvalidArgument(msg)) => {
            let quoted = format!("{path:?}");
            let mut escaped = vec![0;path.len()*6+32];
            let end=k::ls_debug(0,path.as_bytes(),true,true,&mut escaped).unwrap();
            assert_eq!(&escaped[..end as usize],quoted.as_bytes(),"{path:?}");
            let n = k::ls_callback_text(
                code,
                quoted.as_bytes(),
                path.len() as u64 + u64::from(origin),
                buf,
            )
            .unwrap();
            assert_eq!(&buf[..n as usize], msg.as_bytes(), "{path:?} {origin}");
        }
        Err(other) => panic!("{path:?} {origin} {other:?}"),
    }
}

fn reverse_query() -> usize {
    let s = (0..20000)
        .rev()
        .map(|i| format!("k{i:05}={i}"))
        .collect::<Vec<_>>()
        .join("&");
    let map = cb::parse_query_params(&s).unwrap();
    let mut buf = vec![0; s.len() * 3];
    let mut rows = vec![0; (s.len() / 2 + 1) * 3];
    let n = k::ls_query(s.as_bytes(), &mut vec![0; s.len()], &mut buf, &mut rows).unwrap();
    check_map(&map, n, &buf, &rows, s.as_bytes());
    assert_eq!(stream_query(&s,64*1024,false).unwrap().unwrap(),map);
    for tail in ["%E2%82%AC", "%F0%9F", "%A", "é", "=v&dup&a&dup&a"] {
        let long=format!("{}{}&end=x", "k".repeat(65530),tail);
        let expected=cb::parse_query_params(&long);
        for width in 65530..=65536 {
            let got=stream_query(&long,width,true).unwrap().map_err(cb::DuplicateQueryKey);
            assert_eq!(got,expected,"split {width} {tail:?}");
        }
    }
    map.len()
}

// A separate stream keeps the parser corpus stable. Bind refusals use
// out-of-range inputs or an unknown host, so the handle stays empty.
fn ffi_cases() -> usize {
    use ls::ffi::*;
    use std::ptr::null_mut;
    let mut h = exact_local_server_session_create();
    let mut done = 0;
    for (live, host, port, id) in ffi_inputs() {
        let handle = if live {h as i64} else {0};
        let valid = k::ls_id_ok(id).unwrap();
        let bind = k::ls_ffi(1, live, true, host, port, true).unwrap();
        let lookup = k::ls_ffi(2, live, true, 0, 0, valid).unwrap();
        let close = k::ls_ffi(3, live, true, 0, 0, valid).unwrap();
        let missing = k::ls_status(false, false, false).unwrap();
        let status = if lookup == -3 { missing } else { lookup };
        // SAFETY: the reference ignores the environment and class pointers.
        // handle is null or our live session. No operation escapes this loop.
        unsafe {
            assert_eq!(k::ls_jni(bind, 0).unwrap(),
                Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeBindLoopback(
                    null_mut(), null_mut(), handle, host, port), "{live} {host} {port}");
            assert_eq!(k::ls_jni(status, 0).unwrap() as i32,
                Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeListenerPort(
                    null_mut(), null_mut(), handle, id), "{live} {id}");
            assert_eq!(if close == -4 { missing } else { close },
                Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCloseListener(
                    null_mut(), null_mut(), handle, id), "{live} {id}");
        }
        assert_eq!(valid, u64::try_from(id).is_ok());
        done += 1;
    }
    unsafe { exact_local_server_session_destroy(&mut h) };
    done
}

fn main() {
    assert_eq!(k::ls_table(&mut [], 1, 9).unwrap(), 0);
    let mut rng = Rng(0xcafec0ffee);
    let mut tmp = [0; 2048];
    let mut buf = [0; 6144];
    let mut rows = [0; 4096];
    let mut m = [0; 4];
    let mut fields = [0; 3];
    let mut count = 0;
    for i in 0..1_000_000 {
        // Match the numeric value a permissive parser could compute.
        if i % 7 == 0 {
            let prefix = i % 6553;
            let name = ["localhost", "127.0.0.1", "[::1]"][i % 3];
            let malformed = format!("{name}:{prefix}:");
            let candidate = u16::try_from(prefix * 10 + 10).unwrap();
            assert_eq!(
                k::ls_authority(malformed.as_bytes(), candidate.into()).unwrap(),
                cb::host_is_loopback(&malformed, candidate),
                "{malformed:?} {candidate}"
            );
        }
        let port = rng.draw() as u16;
        let listener = port & 1 != 0;
        let wake = port & 2 != 0;
        assert_eq!(k::ls_poll(false, false, i % 2 == 0, listener, wake).unwrap(),
                   reference::readiness(listener, wake));
        let digit = rng.pick(&[
            "", "0", "000", "+", ":", "-", "١", "\r", "\0", "65536", "\u{2000}",
        ]);
        let h = rng.pick(&[
            "localhost",
            "LocalHost",
            "127.0.0.1",
            "[::1]",
            "::1",
            "localhost.",
            "127.0.0.10",
            "[::2]",
            "[::1",
            "",
        ]);
        let host = match rng.draw() % 4 {
            0 => h.into(),
            1 => format!("{h}:{port}"),
            2 => format!("{h}:{digit}{port}"),
            _ => format!("{h}{digit}"),
        };
        assert_eq!(
            k::ls_authority(host.as_bytes(), port.into()).unwrap(),
            cb::host_is_loopback(&host, port),
            "{host:?}"
        );
        assert_eq!(
            k::ls_host(host.as_bytes()).unwrap(),
            ls::LoopbackHost::parse(&host)
                .map(|x| x as u32)
                .unwrap_or(3),
            "{host:?}"
        );
        let mut slug = String::new();
        for _ in 0..rng.draw() % 7 {
            slug.push_str(rng.pick(&[
                "a", "..", "/", "=", "?", "%", "@", "!", "#", "[", "é", "𝄞", "\r", "\n", "\t",
                "\u{3000}", "_", "-", ".", "0", "Z", "z", "~", "'",
            ]));
        }
        if i % 64 == 0 {
            slug.push_str(&"p".repeat([127, 128, 129, 489, 490, 491, 493, 494][rng.draw() % 8]))
        }
        let pipe = if i % 3 == 0 {
            format!(r"\\.\pipe\exacX-{slug}")
        } else {
            format!(r"\\.\pipe\exact-{slug}")
        };
        let expected = match ls::validate_windows_pipe_name(&pipe) {
            Ok(()) => 0,
            Err(LocalServerError::InvalidPipeName(msg))
                if msg == r"Windows named pipes must start with \\.\pipe\exact-" =>
            {
                1
            }
            Err(LocalServerError::InvalidPipeName(msg))
                if msg == "pipe name contains invalid characters or traversal" =>
            {
                2
            }
            other => panic!("{pipe:?} {other:?}"),
        };
        assert_eq!(k::ls_pipe(pipe.as_bytes()).unwrap(), expected, "{pipe:?}");
        let value = char::from(i as u8).to_string();
        let (key, val) = if i % 257 < 128 {
            (&slug, &value)
        } else {
            (&value, &slug)
        };
        assert_eq!(
            k::ls_header(key.as_bytes(), val.as_bytes()).unwrap(),
            !reference::bad_header(key, val),
            "{key:?} {val:?}"
        );
        let path = format!("{}{slug}", rng.pick(&["/", "/x/", "//", ""]));
        check_path(&path, 0, cb::validate_callback_path(&path), &mut buf);
        let ip: IpAddr = match i % 4 {
            0 => IpAddr::from([127, 0, 0, 1]),
            1 => IpAddr::from([0u16, 0, 0, 0, 0, 0, 0, 1]),
            2 => IpAddr::from((rng.draw() as u32).to_be_bytes()),
            _ => IpAddr::from(std::array::from_fn::<_, 8, _>(|_| {
                if rng.draw() % 2 == 0 {
                    rng.draw() as u16
                } else {
                    0
                }
            })),
        };
        let addr = SocketAddr::new(ip, 65535);
        let n = match ip {
            IpAddr::V4(a) => k::ls_origin(&a.octets(), 65535, &mut buf),
            IpAddr::V6(a) => k::ls_origin(&a.octets(), 65535, &mut buf),
        }
        .unwrap();
        assert_eq!(
            &buf[..n as usize],
            ls::loopback_origin(addr).as_bytes(),
            "{ip:?}"
        );
        check_path(&path, n, cb::validate_redirect(ip, &path), &mut buf);
        let n = k::ls_websocket(slug.as_bytes(), &mut buf).unwrap();
        assert_eq!(
            &buf[..n as usize],
            ls::websocket_accept_key(&slug).as_bytes(),
            "{slug:?}"
        );
        let mut q = String::new();
        for _ in 0..rng.draw() % 10 {
            q.push_str(rng.pick(&[
                "a",
                "b",
                "code",
                "error",
                "state",
                "st%61te",
                "&",
                "=",
                "+",
                "%",
                "%2B",
                "%ff",
                "%c3",
                "é",
                "%EF%bf%BD",
                "%zz",
                "%00",
                "%f0%9f",
                "%80",
                "%c0",
            ]));
            if rng.draw() % 5 == 0 {
                q.push_str(&format!("%{:02x}", rng.draw() as u8))
            }
        }
        if i % 2 == 0 {
            q.push_str("&state=n")
        }
        let n = k::ls_query(q.as_bytes(), &mut tmp, &mut buf, &mut rows).unwrap();
        let expected=cb::parse_query_params(&q);
        let streamed=stream_query(&q,16+i as usize%29,true).unwrap().map_err(cb::DuplicateQueryKey);
        assert_eq!(streamed,expected,"streamed query {q:?}");
        match expected {
            Ok(map) => check_map(&map, n, &buf, &rows, q.as_bytes()),
            Err(e) => {
                assert!(n < 0, "{q:?}");
                let j = (-n - 1) as usize * 3;
                assert_eq!(
                    &buf[rows[j] as usize..rows[j + 1] as usize],
                    e.0.as_bytes(),
                    "{q:?}"
                )
            }
        }
        let method = rng.pick(&["GET", "GET", "POST", "", "get"]);
        let version = rng.pick(&["HTTP/1.1", "HTTP/1.0", "HTTP/1.1", "HTTP/1.1 ", "HTTP/2"]);
        let name = rng.pick(&["Host", "HOST", " Host ", "host", "Host", "other"]);
        let extra = rng.pick(&[
            "",
            "\r\nX: 1\r\nx: 2",
            "\r\nHost: localhost",
            "\r\nX",
            "\r\n",
            "\n",
            "\r\n:",
            "",
        ]);
        let mut head =
            format!("{method} /cb?{q} {version}\r\n{name}: {host}{extra}\r\n\r\n").into_bytes();
        if i % 3 == 0 {
            head = format!("GET /cb?{q} HTTP/1.1\r\nHost: localhost:8123\r\n\r\n").into_bytes()
        }
        if i % 5 == 0 {
            let p = rng.draw() % head.len();
            head[p] = rng.draw() as u8
        }
        let decoded = k::ls_lossy(&head, &mut buf).unwrap();
        assert_eq!(
            &buf[..decoded as usize],
            String::from_utf8_lossy(&head).as_bytes(),
            "{head:?}"
        );
        let status =
            k::ls_head(&head, 8123, false, false, &[], &mut m, &mut buf, &mut rows).unwrap();
        let (expected, method, target, headers) = reference::general(&head);
        assert_eq!(status, expected, "{head:?}");
        if status == 0 {
            assert_eq!(&head[..m[0] as usize], method.as_bytes(), "{head:?}");
            assert_eq!(
                &head[m[0] as usize + 1..m[1] as usize],
                target.as_bytes(),
                "{head:?}"
            );
            let mut bytes = vec![];
            for row in rows.chunks_exact(3).take(m[2] as usize) {
                for j in 0..2 {
                    bytes.extend((row[j + 1] - row[j]).to_le_bytes());
                    bytes.extend_from_slice(&buf[row[j] as usize..row[j + 1] as usize])
                }
            }
            assert_eq!(bytes, headers, "{head:?}");
        }
        let captured = i % 17 == 0;
        let mut status = k::ls_head(
            &head, 8123, true, captured, b"/cb", &mut m, &mut buf, &mut rows,
        )
        .unwrap();
        if status == 0 {
            let n = k::ls_query(
                &head[m[3] as usize..m[1] as usize],
                &mut tmp,
                &mut buf,
                &mut rows,
            )
            .unwrap();
            status = k::ls_evaluate(&buf, &rows, n, b"n", &mut fields).unwrap();
            if status == 0 {
                for (field, key) in fields.iter().zip(["state", "code", "error"]) {
                    let row = rows
                        .chunks_exact(3)
                        .take(n as usize)
                        .position(|r| &buf[r[0] as usize..r[1] as usize] == key.as_bytes());
                    assert_eq!(*field as usize, row.map_or(0, |j| j + 1), "{head:?}");
                }
            }
        }
        let mut rule = [0; 2];
        let mut payload = [0; 4];
        assert!(k::ls_rule(8123, b"/cb", b"n", &mut rule, &mut payload).unwrap());
        assert_eq!(&payload, b"/cbn");
        let mut summary = [0; 2];
        let packed_count = k::ls_callback_params(&head, &rule, &payload, captured, &mut summary,
                                          &mut tmp, &mut buf, &mut rows).unwrap();
        assert_eq!(summary[1], 3);
        let combined = if summary[0] == 0 {
            k::ls_evaluate(&buf, &rows, packed_count, &payload[3..], &mut fields).unwrap()
        } else { summary[0] };
        assert_eq!(combined, status, "{head:?}");
        let code = k::ls_outcome(3, status, true).unwrap();
        let end = k::ls_reply(code, &mut buf).unwrap() as usize;
        assert_eq!(
            &buf[..end],
            reference::answer(&head, "/cb", "n", captured).as_bytes(),
            "{head:?}"
        );
        count += 1;
    }
    println!("{count} {} {}", reverse_query(), ffi_cases());
}

include!("common.inc");
