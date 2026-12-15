use exact_pkg_local_server::callback::host_is_loopback;
fn main() {
    for listener in [false, true] {
        for wake in [false, true] {
            let result = reference::readiness(listener, wake);
            println!("ls_poll(failed: false, interrupted: false, windows: false, listener: {listener}, wake: {wake})=={result}");
        }
    }
    more();
    lifecycle();
    let tests = include_str!("../src/callback_tests.rs");
    let corpus = tests
        .split("let accepted = [")
        .nth(1)
        .unwrap()
        .split("let wrong:")
        .next()
        .unwrap();
    let mut hosts: Vec<_> = corpus
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|s| (s.to_string(), 8123u16))
        .collect();
    for h in ["LOCALhost", "127.0.0.1", "[::1]"] {
        for (suffix, port) in [
            ("", 0),
            ("0", 0),
            ("9", 9),
            ("00008", 8),
            ("65535", 65535),
            ("65536", 0),
            ("00000000000000000001", 1),
            ("/", 0),
            (";", 0),
            ("1:2", 1),
        ] {
            hosts.push((format!("{h}:{suffix}"), port));
        }
        for end in ["!", "0", ":", "x1"] {
            hosts.push((format!("{h}{end}"), 1));
        }
    }
    // A colon treated as a digit contributes ten to the port.
    for (authority, port) in [
        ("localhost::", 10),
        ("127.0.0.1:8:", 90),
        ("[::1]:1:", 20),
        ("localhost:09", 9),
        ("127.0.0.1:89", 89),
        ("[::1]:19", 19),
    ] {
        hosts.push((authority.to_owned(), port));
    }
    let mut seed = 9137u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let port = seed as u16;
        hosts.push((format!("localhost:{}", port ^ ((seed >> 31) as u16)), port));
    }
    for (h, p) in hosts {
        println!(
            "ls_authority(s: b{h:?}, port: {p})=={}",
            host_is_loopback(&h, p)
        );
    }
    for q in ["z=0&a=1&z=2&a=3", "x=0&a=1&%61=2&x=3&a=4"] {
        let key = cb::parse_query_params(q).unwrap_err().0;
        println!(
            "ls_check_query(q: {}, dup: true, want: {})",
            bytes(q),
            bytes(key)
        );
    }
    // Duplicate empty names with identical end offsets and unequal values.
    let head = b"GET / HTTP/1.1\r\n: first\r\n:\r\nHost: localhost:8123\r\n\r\n";
    let (status, method, target, headers) = reference::general(head);
    println!(
        "ls_check_head(head: {}, status: {status}, method: {}, target: {}, headers: {})",
        bytes(head),
        bytes(method),
        bytes(target),
        bytes(headers)
    );
}

use exact_pkg_local_server::{self as ls, callback as cb, LocalServerError};
use std::net::{IpAddr, SocketAddr};

fn bytes(s: impl AsRef<[u8]>) -> String {
    let mut lit = String::from("b\"");
    for &b in s.as_ref() {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            lit.push(char::from(b))
        } else {
            lit.push_str(&format!("\\x{b:02x}"))
        }
    }
    lit.push('"');
    lit
}
include!("common.inc");
fn more() {
    for h in [
        "127.0.0.1",
        "::1",
        "localhost",
        "LOCALHOST",
        "0.0.0.0",
        "203.0.113.5",
        "",
        "127.0.0.1.",
        "::",
        "localhost\0",
    ] {
        let code = ls::LoopbackHost::parse(h).map(|v| v as u32).unwrap_or(3);
        println!("ls_host(s: {})=={code}", bytes(h));
    }
    for i in [0, 1, 2, 3, 7, 255] {
        let f = ls::LoopbackHost::from_code(i)
            .map(|v| if v.ip().is_ipv6() { 6 } else { 4 })
            .unwrap_or(0);
        println!("ls_family(code: {i})=={f}");
    }
    for h in [
        "127.0.0.1",
        "0.0.0.0",
        "255.255.255.255",
        "::1",
        "::",
        "::ffff:1.2.3.4",
        "1:0:0:2:0:0:3:4",
        "fcfe:ffff::",
        "1:2:3:4:5:6:7:8",
    ] {
        let ip: IpAddr = h.parse().unwrap();
        let raw = match ip {
            IpAddr::V4(a) => bytes(a.octets()),
            IpAddr::V6(a) => bytes(a.octets()),
        };
        for port in [0, 65535] {
            println!(
                "ls_check_origin(ip: {raw}, port: {port}, want: {})",
                bytes(ls::loopback_origin(SocketAddr::new(ip, port)))
            );
        }
    }
    for name in [
        "auth-1",
        "",
        r"..\escape",
        "ok.",
        "a..b",
        "._-09AZaz",
        "Z[",
        "a/",
        "a\\",
        &"x".repeat(128),
        &"x".repeat(129),
        "~",
        "é",
        "other",
        "spoof",
    ] {
        let s = if name == "spoof" {
            r"\\.\pipe\exacX-ok".to_owned()
        } else if name == "other" {
            r"\\.\pipe\other".to_owned()
        } else {
            format!(r"\\.\pipe\exact-{name}")
        };
        let n = match ls::validate_windows_pipe_name(&s) {
            Ok(()) => 0,
            Err(LocalServerError::InvalidPipeName(m)) if m.starts_with("Windows") => 1,
            Err(_) => 2,
        };
        println!("ls_pipe(s: {})=={n}", bytes(s));
    }
    for s in [
        "",
        "/",
        "auth",
        "/auth?x=1",
        "/a/../b",
        "/a b",
        "/..",
        "/../",
        "/Bad\n/..",
        "/...",
        "/é",
        "/a%20",
        "/-._~!$&'()*+,;=:@/%",
        "/0AZaz9",
        "/\0",
        "/a#",
        "/../ab",
    ] {
        println!(
            "ls_path(s: {}, origin: 0)=={}",
            bytes(s),
            path_code(cb::validate_callback_path(s))
        );
    }
    for (ip, n) in [("127.0.0.1", 22), ("::1", 18)] {
        for size in [511 - n, 512 - n, 513 - n] {
            let s = format!("/{}", "p".repeat(size - 1));
            println!(
                "ls_path(s: {}, origin: {n})=={}",
                bytes(&s),
                path_code(cb::validate_redirect(ip.parse().unwrap(), &s))
            );
        }
    }
    for key in [
        "dGhlIHNhbXBsZSBub25jZQ==",
        "",
        "  \t",
        "\u{2000}x\u{3000}",
        "키",
        "abc def",
        &"a".repeat(19),
        &"b".repeat(20),
        &"d".repeat(28),
        &"e".repeat(84),
    ] {
        println!(
            "ls_check_ws(key: {}, want: {})",
            bytes(key),
            bytes(ls::websocket_accept_key(key))
        );
    }
    for q in [
        "",
        "&&=a",
        "a",
        "a=b&c=d",
        "a=b&a",
        "state=bad&state=good",
        "code=a&code=b&state=n",
        "state=x&st%61te=y",
        "code=a%20b&state=n",
        "code=a&code=b&state=good",
        "code=c&state=good",
        "z=last&b=mid&a=first&c=new",
        "b=b&a=x&b=c",
        "a=+%2B%20%fF%fe",
        "%ff=ff&%FE=f",
        "%=%A&%2g=%xx",
        "%00=x&x=%e2%82",
        "é=á&x=%ed%a0%80&y=%f0%90%80%80",
        "abc==d&&=f&end&",
    ] {
        let (dup, data) = match cb::parse_query_params(q) {
            Ok(m) => (false, map_bytes(m)),
            Err(e) => (true, e.0.into_bytes()),
        };
        println!(
            "ls_check_query(q: {}, dup: {dup}, want: {})",
            bytes(q),
            bytes(data)
        );
    }
    println!(
        "ls_check_schema({})",
        bytes(serde_json::to_vec(&ls::schema()).unwrap())
    );
    for (i, n) in [
        cb::MAX_HTTP_REQUEST_BYTES,
        cb::CONNECTION_DEADLINE.as_millis() as usize,
        cb::MAX_REDIRECT_URI_BYTES,
    ]
    .into_iter()
    .enumerate()
    {
        println!("ls_limits(field: {i})=={n}")
    }
    http_vectors();
    ffi_vectors();
}
fn ffi_vectors() {
    use ls::ffi::*;
    use std::ptr::null_mut;
    let mut h = exact_local_server_session_create();
    let mut r = ExactListenerRecord::default();
    unsafe {
        for (live, record, host) in [
            (false, true, 0),
            (false, false, 0),
            (true, false, 0),
            (true, true, 3),
            (true, true, 255),
        ] {
            let status = exact_local_server_bind_loopback(
                if live { h } else { null_mut() },
                host,
                0,
                if record { &mut r } else { null_mut() },
            );
            println!("ls_ffi(op: 1, live: {live}, record_ok: {record}, host: {host}, port: 0, id_ok: true)=={}",status as i32)
        }
        for (host, port) in [
            (7, 0),
            (0, 70000),
            (-1, 0),
            (0, -1),
            (256, 0),
            (255, 0),
            (0, 65536),
        ] {
            let code =
                Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeBindLoopback(
                    null_mut(),
                    null_mut(),
                    h as i64,
                    host,
                    port,
                );
            println!("ls_jni(status: ls_ffi(op: 1, live: true, record_ok: true, host: {host}, port: {port}, id_ok: true), value: 0)=={code}");
        }
        let status = exact_local_server_close_listener(h, 42);
        println!(
            "ls_status(bind: false, ok: false, refused: false)=={}",
            status as i32
        );
        exact_local_server_session_destroy(&mut h);
    }
}
fn http_vectors() {
    let mut cases = vec![
        b"GET /cb?state=n HTTP/1.1\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\nHost: evil.example\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\nHost: 127.0.0.1\r\nHost: evil.example\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\nHOST: localhost:8123\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\nHost: [::1]:8122\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\nHost: [::1]\r\nError\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\n Host : [::1]\r\n\r\n".to_vec(),
        b"GET /cb?state=n HTTP/1.1\r\nHost: [::1]\r\n\r\n\xff".to_vec(),
        b"POST /cb?state=n HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n".to_vec(),
        b"GET /cb HTTP/1.0\r\nHost: 127.0.0.1\r\nX: old\r\nx: new\r\n\r\n".to_vec(),
        vec![],
        b"GET".to_vec(),
        b"GET / HTTP/2".to_vec(),
        b"GET / HTTP/1.1 extra".to_vec(),
    ];
    for t in [
        "/cb",
        "/wrong",
        "/elsewhere",
        "/cb?state=n",
        "/cb?state=x",
        "/cb?state=",
        "/cb?state=n&code=%20a&error=denied",
        "/cb?code=a&code=b&state=n",
        "/cb?state=bad&state=good",
        "/cb?code=abc&state=xyz",
        "/cb?code=ok&state=s1",
        "/oauth/cb?code=c1&state=wrong-nonce",
        "/oauth/cb?code=code%20a&state=nonce-alpha",
        "/oauth/cb?code=replayed&state=nonce-alpha",
        "/oauth/cb?code=code-b&state=nonce-beta",
        "/auth?code=auth-ok&state=st-123",
    ] {
        cases.push(format!("GET {t} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").into_bytes());
    }
    for head in cases {
        let s = String::from_utf8_lossy(&head);
        let (path, nonce) = if s.contains("/oauth/") {
            (
                "/oauth/cb",
                if s.contains("nonce-beta") {
                    "nonce-beta"
                } else {
                    "nonce-alpha"
                },
            )
        } else if s.contains("/auth?") {
            ("/auth", "st-123")
        } else {
            ("/cb", "n")
        };
        let captured = s.contains("replayed");
        let wire = reference::answer(&head, path, nonce, captured);
        println!(
            "ls_check_hit(head: {}, path: {}, nonce: {}, captured: {captured}, want: {})",
            bytes(&head),
            bytes(path),
            bytes(nonce),
            bytes(wire)
        );
        let (status, method, target, headers) = reference::general(&head);
        println!(
            "ls_check_head(head: {}, status: {status}, method: {}, target: {}, headers: {})",
            bytes(&head),
            bytes(method),
            bytes(target),
            bytes(headers)
        );
    }
}

fn host_trace(oauth: bool, refuse: bool, cancel: bool) {
    use exact_module_door::lease::HostCoordinatorRegistry;
    use exact_module_door::{
        Binding, CallOrigin, DoorError, ModuleDoor, PermissionState, SessionGrants,
    };
    use exact_module_schema::{
        predicates::{PredicateOp, PredicateTerm, ResponsePredicate},
        Target,
    };
    use ls::server::{HostReply, LocalServerNativeHost};
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};
    let mut grants = SessionGrants::default();
    grants.capabilities.insert("net.listen.loopback".into());
    let mut door = ModuleDoor::new(21, 1, Target::Ios, vec![ls::schema()], grants, false).unwrap();
    door.bind_package(
        ls::PACKAGE_ID,
        "default",
        Binding::Real,
        BTreeSet::from(["loopback".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    if refuse {
        door.register_response_predicates(
            ls::PACKAGE_ID,
            vec![ResponsePredicate {
                name: "seeded-refusal".into(),
                operation: "bindLoopback".into(),
                lhs: PredicateTerm::ReplyField {
                    field: "listenerId".into(),
                },
                op: PredicateOp::Eq,
                rhs: PredicateTerm::IntLit { value: 0 },
                admission: true,
            }],
        );
    }
    let mut host = LocalServerNativeHost::new_real();
    let mut coords = HostCoordinatorRegistry::default();
    let (holder, _) = door
        .admit_call(
            &mut coords,
            ls::PACKAGE_ID,
            "closeListener",
            &BTreeMap::from([("listenerId".into(), json!(99))]),
            7,
            CallOrigin::App,
            false,
            true,
            false,
            None,
            None,
        )
        .unwrap();
    let pending = if oauth {
        host.bind_oauth_callback(&mut door, &mut coords, 1, "127.0.0.1", "/cb", "n")
    } else {
        host.bind_loopback(&mut door, &mut coords, 1, "127.0.0.1", 0)
    };
    let HostReply::Pending { request_id: bind } = pending.unwrap() else {
        panic!()
    };
    let HostReply::Pending { request_id: close } = host
        .close_listener(&mut door, &mut coords, 1, if oauth { 1_000_001 } else { 1 })
        .unwrap()
    else {
        panic!()
    };
    let queued = host.queued_call_count();
    let live = host.active_listener_count();
    let ready = if cancel {
        host.destroy(&mut door, &mut coords);
        vec![]
    } else {
        door.deliver_reply(&mut coords, holder.request_id, &Ok(json!(false)))
            .unwrap()
    };
    let replies = host.resume(&mut door, &mut coords, ready);
    let mut trace = vec![];
    for (id, r) in replies {
        let answer = match r {
            Ok(v) if v.is_object() => v["listenerId"].as_u64().unwrap(),
            Ok(v) => v.as_bool().unwrap() as u64,
            Err(DoorError::ProtocolViolation { .. }) => u64::MAX,
            other => panic!("{other:?}"),
        };
        trace.extend(id.to_le_bytes());
        trace.extend(answer.to_le_bytes());
    }
    println!("ls_check_flow(oauth: {oauth}, refuse: {refuse}, cancel: {cancel}, bind: {bind}, close: {close}, queued: {queued}, live: {live}, left: {}, active: {}, trace: {})",host.queued_call_count(),host.active_listener_count(),bytes(trace));
    if !cancel {
        host.destroy(&mut door, &mut coords)
    }
}

fn lifecycle() {
    for oauth in [false, true] {
        for refuse in [false, true] {
            host_trace(oauth, refuse, false)
        }
    }
    host_trace(false, false, true);
    let mut session = ls::LocalServerSession::default();
    let mut table = vec![];
    let mut ids = vec![];
    for host in ["localhost", "127.0.0.1", "localhost"] {
        let (id, _) = session.bind_loopback(host, 0).unwrap();
        ids.push(id);
        table.push(id as u8);
        table.push(session.active_listener_count() as u8);
    }
    for id in [ids[1], ids[1], 42, ids[0]] {
        table.push(session.close_listener(id) as u8);
        table.push(session.active_listener_count() as u8);
    }
    session.destroy();
    table.push(session.active_listener_count() as u8);
    table.push(matches!(
        session.bind_loopback("127.0.0.1", 0),
        Err(LocalServerError::Destroyed)
    ) as u8);
    println!("ls_check_session({})", bytes(table));

    use exact_module_door::Binding;
    use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, StepEnv};
    use exact_module_schema::Target;
    use serde_json::json;
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let reducer = ls::LocalServerReducer;
    let mut state = reducer.initial_state();
    println!(
        "ls_check_initial({})",
        bytes(serde_json::to_vec(&state.session).unwrap())
    );
    for (host, port) in [
        ("127.0.0.1", 0),
        ("::1", 65536),
        ("bad", 1),
        ("localhost", 65535),
    ] {
        let id = state.session["nextId"].as_u64().unwrap();
        let (next, effects) = reducer.step(
            &state,
            &ReducerInput::Call {
                request_id: 10,
                operation: "bindLoopback".into(),
                args: std::collections::BTreeMap::from([
                    ("host".into(), json!(host)),
                    ("port".into(), json!(port)),
                ]),
            },
            &env,
        );
        let ReducerEffect::Reply {
            request_id: 10,
            result,
        } = &effects[0]
        else {
            panic!()
        };
        let (tag, family, assigned) = match result {
            Ok(v) => {
                let addr: SocketAddr = v["address"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("http://")
                    .unwrap()
                    .parse()
                    .unwrap();
                (1, if addr.is_ipv6() { 6 } else { 4 }, addr.port())
            }
            Err(e) => {
                assert_eq!(e, "NON_LOOPBACK_REFUSED");
                (3, 0, 0)
            }
        };
        println!("ls_check_reducer(host: {}, id: {id}, port: {port}, tag: {tag}, family: {family}, assigned: {assigned}, next: {})",bytes(host),next.session["nextId"]);
        state = next;
    }
}
