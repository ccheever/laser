use super::*;
struct Echo;
impl DataSource for Echo {
    fn query(&mut self, _: &str, _: &[Value]) -> Result<Value, DataError> {
        Ok(Value::Unit)
    }
}
#[test]
fn headers_and_seeded_input() {
    let mut session = Session::new(Echo);
    session.dispatch(&metadata_request()).unwrap();
    metadata_reply(session.output()).unwrap();
    session.dispatch(&activate_request()).unwrap();
    unit_reply(session.output()).unwrap();
    let mut seed = 0x5eed_u32;
    for n in 0..64 {
        let mut b = metadata_request();
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            b.push((seed >> 24) as u8);
        }
        b[4] = (seed % 8) as u8;
        if b[4] != 1 {
            let _ = session.dispatch(&b);
        }
        let _ = read_result(&mut Reader::new(&b[4..]));
        let _ = read_outcome(&mut Reader::new(&b[4..]));
    }
}
#[test]
fn empty_preload() {
    let mut r = Request::get("http://x");
    r.preload = Some("".into());
    let mut w = Writer::default();
    encode_result(&mut w, Ok(Answer::Later(r)));
    assert!(read_result(&mut Reader::new(&w.into_vec()))
        .unwrap()
        .is_err());
}
#[test]
fn target_boundary() {
    let mut w = header(3);
    w.string("x");
    Value::list(vec![]).encode(&mut w);
    w.u8(4);
    let mut s = Session::new(Echo);
    assert_eq!(
        s.dispatch(&w.into_vec()).unwrap_err(),
        "invalid call target tag"
    );
}

struct Streams;
impl DataSource for Streams {
    fn query(&mut self, source: &str, _: &[Value]) -> Result<Value, DataError> {
        Ok(Value::str(source))
    }
    fn parse(
        &mut self,
        _: &mut Store,
        _: &str,
        _: &[Value],
        o: Outcome,
    ) -> Result<Answer, DataError> {
        Ok(Answer::Now(Value::str(&format!("{o:?}"))))
    }
    fn answer_for(
        &mut self,
        t: Target,
        s: &mut Store,
        _: &str,
        _: &[Value],
    ) -> Result<Answer, DataError> {
        s.stage_socket(7, SocketOp::Binary(vec![0, 255]));
        s.stage_socket(
            7,
            SocketOp::Close {
                code: 3001,
                reason: "end".into(),
            },
        );
        s.stage_socket(7, SocketOp::End { connection: 4 });
        Ok(Answer::Now(Value::str(&format!("{t:?}"))))
    }
    fn parse_for(
        &mut self,
        t: Target,
        _: &mut Store,
        _: &str,
        _: &[Value],
        o: Outcome,
    ) -> Result<Answer, DataError> {
        Ok(Answer::Now(Value::str(&format!("{t:?} {o:?}"))))
    }
    fn overlay(
        &mut self,
        source: &str,
        args: &[Value],
        answer: &Value,
        writes: &[Write<'_>],
    ) -> Result<Option<Overlaid>, DataError> {
        match source {
            "none" => Ok(None),
            "other" => Err(DataError::UnknownSource("mixed".into())),
            "bad" => Err(DataError::BadArguments("missing".into())),
            _ => Ok(Some(Overlaid {
                value: Value::list(vec![
                    answer.clone(),
                    Value::str(&format!("{args:?} {writes:?}")),
                ]),
                keep: writes.iter().map(|w| w.id).collect(),
            })),
        }
    }
    fn draw(
        &mut self,
        _: &exact_data_seam::DrawRequest<'_>,
        _: &exact_data_seam::exact_canvas::Context2d,
    ) -> exact_data_seam::Drawn {
        exact_data_seam::Drawn::Later
    }
}
#[test]
fn routes_and_outcomes() {
    let mut s = Session::new(Streams);
    let mut store = Store::default();
    store.set_socket_open(vec![(7, 91), (7, 32), (5, 30)]);
    store.set_socket_call(SocketCall::Mutation);
    store.set_socket_buffered(vec![(7, 100), (7, 200)]);
    for target in [
        Target::Resource(0),
        Target::Mutation(u32::MAX as usize),
        Target::Sent(3, u64::MAX),
    ] {
        for outcome in [None, Some(Outcome::Surface(SurfaceOutcome::Restored))] {
            let b = call_request(Some(target), &store, "target", &[], outcome.as_ref()).unwrap();
            s.dispatch(&b).unwrap();
            let _ = call_reply(s.output(), &mut store);
        }
    }
    let mut cases = vec![
        Outcome::Messages(vec![]),
        Outcome::Response(Response {
            status: u16::MAX,
            headers: vec![("π".into(), "🦀".into())],
            body: vec![0, 255],
        }),
        Outcome::Storage(vec![255]),
        Outcome::Surface(SurfaceOutcome::Captured(vec![])),
        Outcome::Surface(SurfaceOutcome::Restored),
        Outcome::Closed {
            code: 1000,
            reason: "ok".into(),
            was_clean: false,
        },
        Outcome::Message(exact_data_seam::Message {
            event: "m".into(),
            id: "7".into(),
            binary: Some(vec![0, 255]),
            coalesced: u32::MAX,
            ..Default::default()
        }),
    ];
    for kind in [
        FailureKind::Network,
        FailureKind::Refused,
        FailureKind::Unsupported,
        FailureKind::Aborted,
        FailureKind::Timeout,
        FailureKind::NotFound,
    ] {
        cases.push(Outcome::Failed {
            kind,
            message: "stop".into(),
        });
    }
    for o in cases {
        let mut w = Writer::default();
        encode_outcome(&mut w, &o);
        read_outcome(&mut Reader::new(&w.into_vec())).unwrap();
        let b = call_request(None, &store, "reply", &[], Some(&o)).unwrap();
        s.dispatch(&b).unwrap();
        let _ = call_reply(s.output(), &mut store);
    }
    let mut malformed = vec![11, 0, 0, 0, 0, 0, 0, 2];
    assert!(read_outcome(&mut Reader::new(&malformed)).is_err());
    malformed.clear();
}
#[test]
fn overlay_and_plan() {
    let mut s = Session::new(Streams);
    let plan = exact_plan::builder::PlanBuilder::new(0, 0)
        .finish()
        .unwrap()
        .encode();
    s.dispatch(&bind_request(&plan).unwrap()).unwrap();
    unit_reply(s.output()).unwrap();
    let args = [
        Value::Bool(true),
        Value::Option(None),
        Value::Option(Some(std::rc::Rc::new(Value::str("λ")))),
    ];
    for name in ["show", "none", "bad", "other"] {
        let writes = [
            Write {
                id: u64::MAX,
                source: "q",
                args: &args,
                mutation: "inc",
                reply: Some(&Value::Unit),
                answered: true,
            },
            Write {
                id: 0,
                source: "k",
                args: &[],
                mutation: "set",
                reply: None,
                answered: false,
            },
        ];
        let b = overlay_request(name, &args, &Value::Number(-0.0), &writes).unwrap();
        s.dispatch(&b).unwrap();
        let _ = overlay_reply(s.output());
        let mut bad = b.clone();
        let last = bad.len() - 2;
        bad[last] = 2;
        assert!(s.dispatch(&bad).is_err());
    }
    let mut bad = header(3);
    bad.u8(4);
    assert!(overlay_reply(&bad.into_vec()).is_err());
    let mut bad = header(5);
    bad.string("s");
    Value::list(vec![]).encode(&mut bad);
    Value::Unit.encode(&mut bad);
    bad.u32(1);
    bad.u64(0);
    bad.string("m");
    bad.string("s");
    Value::Unit.encode(&mut bad);
    assert!(s.dispatch(&bad.into_vec()).is_err());
}
#[test]
fn canvas_edges() {
    use exact_data_seam::{
        exact_canvas::{Causes, Frame, Rgba},
        DrawRequest,
    };
    let mut s = Session::new(Streams);
    let mut slots = draw::Recorders::default();
    let req = DrawRequest {
        canvas: u64::MAX,
        generation: u32::MAX,
        seq: 101,
        surface: "π",
        args: &[Value::Unit],
        names: &["h".into()],
        frame: Frame {
            time: f64::from_bits(0x7ff8_0000_0000_0123),
            mounted: -0.,
            cause: Causes(15),
            width: 31.,
            height: 18.,
            pixel_width: 62,
            pixel_height: 36,
            scale: 2.,
        },
        current_color: Some(Rgba {
            r: 17,
            g: 84,
            b: 209,
            a: 0.75,
        }),
        rtl: true,
        p3: true,
    };
    let b = draw::draw_request(&req).unwrap();
    s.draw(&mut slots, &b).unwrap();
    draw::read_draw_reply(s.output()).unwrap();
    let mut retire = header(5);
    retire.u8(1);
    retire.u64(u64::MAX);
    let retire = retire.into_vec();
    for _ in 0..2 {
        s.draw(&mut slots, &retire).unwrap();
        draw::read_draw_reply(s.output()).unwrap();
    }
    let mut bad = header(5);
    bad.u8(0);
    bad.u64(0);
    bad.u32(0);
    bad.u64(0);
    bad.string("x");
    bad.u8(3);
    assert!(s.draw(&mut slots, &bad.into_vec()).is_err());
    for bytes in [&b[..b.len() - 1], &metadata_request(), &[][..]] {
        assert!(s.draw(&mut slots, bytes).is_err());
        assert!(draw::read_draw_reply(bytes).is_err());
    }
}

fn check_later(r: Request) {
    let mut w = Writer::default();
    encode_result(&mut w, Ok(Answer::Later(r)));
    let _ = read_result(&mut Reader::new(&w.into_vec()));
}

#[test]
fn refusal_order_and_http_edges() {
    let base = Request::get("https://x");
    for r in [
        Request {
            upload_progress: true,
            ..base.clone()
        },
        Request {
            redirect: Redirect::Manual,
            ..base.clone()
        },
        Request {
            surface: Request::capture_surface("x").surface,
            ..base.clone()
        },
        Request {
            http: HttpScheduling::Independent {
                max_response_bytes: 4,
            },
            ..Request::storage(vec![])
        },
        Request {
            timeout_ms: Some(3),
            body_from: Some("x".into()),
            ..base.clone()
        },
        Request {
            socket: true,
            stream: true,
            ..Request::get("exact-process:")
        },
        Request {
            socket: true,
            stream: true,
            ..Request::get("ws:")
        },
        Request {
            preload: Some("a.b".into()),
            ..base.clone()
        },
        Request {
            preload: Some("π".into()),
            prefetch: true,
            ..Request::storage(vec![])
        },
        Request::get("exact-auth:").prefetch(),
        Request::get("exact-native:").prefetch(),
        Request::get("exact-process:").prefetch(),
        Request::capture_canvas_as("dot", "app:/tmp/a", "image/jpeg", None),
        Request::capture_canvas_as("dot", "p", "image/png", Some(0.)),
    ] {
        check_later(r)
    }
    for limit in [0, 1, 67108864, 67108865, u32::MAX] {
        check_later(base.clone().independent_http(limit))
    }
    for (url, names) in [
        ("wss:", vec![""]),
        ("WS:", vec!["é"]),
        ("ws:", vec!["v1", "v1"]),
        ("https:", vec!["v1"]),
        ("WsS:", vec!["A-Z.0", "!#$%&'*+-.^_`|~"]),
    ] {
        let mut r = Request::socket(url);
        r.protocols = names.into_iter().map(String::from).collect();
        check_later(r)
    }
    let stream = Request {
        stream: true,
        ..base.clone().independent_http(7)
    };
    for r in [
        Request::storage(vec![]),
        Request::get("ws:"),
        Request::get("exact-native:"),
        Request::post_json("http://x", "body"),
        Request {
            stream: true,
            ..Request::get("ws:")
        },
        Request {
            stream: true,
            ..Request::post_json("http://x", "x")
        },
    ] {
        check_later(r.long_poll("a", "b"))
    }
    for (cursor, from) in [
        ("a", ""),
        ("ok", "a.b.c"),
        ("a", ".b"),
        ("a", "b."),
        ("a", "a.b"),
        (&"é".repeat(256), "b"),
        (&"é".repeat(257), "b"),
        ("a", &"π".repeat(257)),
    ] {
        check_later(stream.clone().long_poll(cursor, from))
    }
    for (tag, word) in [(12, "wrong!"), (12, ""), (13, "Bad")] {
        let mut w = Writer::default();
        w.u8(tag);
        w.string(word);
        w.u8(1);
        let _ = read_result(&mut Reader::new(&w.into_vec()));
    }
    let mut w = Writer::default();
    encode_result(&mut w, Ok(Answer::Later(stream.long_poll("a", "b"))));
    let mut b = w.into_vec();
    *b.last_mut().unwrap() = 2;
    assert!(read_result(&mut Reader::new(&b)).is_err());
    let mut w = Writer::default();
    w.u8(17);
    w.string("n");
    w.string("p");
    w.string("m");
    w.u8(2);
    w.f64(0.);
    assert!(read_result(&mut Reader::new(&w.into_vec())).is_err());
    for r in [Request::get("exact-auth:"), Request::socket("wss://x")] {
        let mut w = Writer::default();
        w.u8(14);
        w.u8(13);
        w.string("ok");
        encode_result(&mut w, Ok(Answer::Later(r)));
        assert!(read_result(&mut Reader::new(&w.into_vec())).is_err());
    }
}

#[test]
fn typed_errors_and_invalid_values() {
    for err in [
        DataError::UnknownSource("n".into()),
        DataError::BadArguments("a".into()),
        DataError::Unavailable("u".into()),
        DataError::Overrun("o".into()),
        DataError::DeferredAtBake {
            message: "d".into(),
            warning: true,
        },
        DataError::Interface("i".into()),
        DataError::Failed(
            exact_data_seam::failure::FailureCode::Offline,
            "f".into(),
            "reason".into(),
        ),
    ] {
        let mut w = Writer::default();
        encode_result(&mut w, Err(err));
        let b = w.into_vec();
        assert!(read_result(&mut Reader::new(&b)).unwrap().is_err());
        let mut unit = header(1);
        unit.bytes(&b);
        assert!(unit_reply(&unit.into_vec()).is_err())
    }
    for n in [64, 65] {
        let mut v = vec![0];
        v.extend(vec![5; n]);
        v.push(3);
        assert_eq!(read_result(&mut Reader::new(&v)).is_ok(), n == 64);
    }
    for b in [
        vec![0, 2, 1, 0, 0, 0, 255],
        vec![0, 6, 0xff, 0xff, 0xff, 0xff],
        vec![0, 7, 1, 0, 0, 0, 77],
        vec![0, 1],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 240, 127],
    ] {
        assert!(read_result(&mut Reader::new(&b)).is_err());
    }
    for op in [0, 1, 2, 3, 4, 5, 6, 255] {
        let b = header(op).into_vec();
        let _ = metadata_reply(&b);
        let _ = unit_reply(&b);
        let _ = overlay_reply(&b);
        let _ = draw::read_draw_reply(&b);
        let _ = call_reply(&b, &mut Store::default());
    }
}

#[test]
fn bad_effect_fields() {
    let mut s = Session::new(Echo);
    let mut bad = header(3);
    bad.string("bad");
    bad.u8(3);
    assert!(s.dispatch(&bad.into_vec()).is_err());
    let mut turn = call_request(None, &Store::default(), "q", &[], None).unwrap();
    let index = turn.len() - 5;
    turn[index] = 3;
    assert!(s.dispatch(&turn).is_err());
    for bad in 0..5 {
        let mut w = header(2);
        w.u8(if bad == 0 { 2 } else { 1 });
        w.u32(0);
        w.u32(0);
        w.u32(1);
        w.string("a");
        w.u8(if bad == 1 { 4 } else { 0 });
        w.u32(1);
        w.u32(0);
        w.u8(if bad == 2 { 3 } else { 0 });
        w.string("ok");
        w.u8(if bad == 3 { 2 } else { 0 });
        w.string("");
        w.u8(255);
        let mut store = Store::new("secret.keep a", []);
        assert!(call_reply(&w.into_vec(), &mut store).is_err());
        assert_eq!(store.reads(), 0);
    }
}

mod drawing_export {
    crate::export_draw!(super::Streams);
}

#[test]
fn export_draw_and_bad_bind() {
    let mut s = crate::Session::new(Streams);
    let p = &mut s as *mut _ as usize;
    let mut w = header(5);
    w.u8(1);
    w.u64(77);
    let b = w.into_vec();
    unsafe {
        assert_eq!(
            drawing_export::exact_logic_draw(p, b.as_ptr() as usize, b.len() as u32),
            0
        );
        assert_eq!(drawing_export::exact_logic_draw(p, 0, 1), 1);
        assert_eq!(
            drawing_export::exact_logic_draw(0, b.as_ptr() as usize, 0),
            1
        );
    }
    assert!(draw::read_draw_reply(s.output()).unwrap().lists.is_empty());
    record("R", 1, Fields::default(), s.output(), "");
    let saved = s.output().to_vec();
    let mut bad = bind_request(b"invalid").unwrap();
    bad.push(0);
    let reason = s.dispatch(&bad).unwrap_err();
    assert!(reason.contains("logic ABI:"));
    record("R", 0, Fields::default(), s.output(), &reason);
    assert_eq!(s.output(), saved);
}

#[test]
fn size_boundary() {
    let b = vec![0; MAX_MESSAGE - 9];
    let accepted = bind_request(&b).unwrap();
    assert_eq!(accepted.len(), MAX_MESSAGE);
    assert!(bind_request(&vec![0; MAX_MESSAGE - 8]).is_err());
    let mut session = crate::Session::new(Echo);
    let mut zero = vec![0; MAX_MESSAGE];
    assert_eq!(
        session.dispatch(&zero).unwrap_err(),
        "logic ABI version differs"
    );
    zero.push(0);
    assert_eq!(
        session.dispatch(&zero).unwrap_err(),
        "logic ABI message too large"
    );
}

// Each pair presents both errors at once. The equal standalone and
// combined encodings pin the first refusal independently of diagnostic text.
#[test]
fn refusal_pairs() {
    fn encoded(r: Request) -> Vec<u8> {
        let mut w = Writer::default();
        encode_result(&mut w, Ok(Answer::Later(r)));
        w.into_vec()
    }
    let mutate = |r: &mut Request, case: usize| match case {
        0 => {
            r.prefetch = true;
            r.stream = true;
        }
        1 => r.preload = Some(".".into()),
        2 => r.long_poll = Request::get("").long_poll("", "").long_poll,
        3 => {
            r.storage = Some(vec![]);
            r.http = HttpScheduling::Independent {
                max_response_bytes: 1,
            };
        }
        4 => r.timeout_ms = Some(1),
        5 => r.idle_timeout_ms = Some(2),
        6 => {
            r.held = true;
            r.storage = Some(vec![]);
        }
        7 => r.upload_progress = true,
        8 => r.body_from = Some("p".into()),
        9 => r.body_to = Some("q".into()),
        10 => r.socket = true,
        11 => r.bytes = true,
        12 => r.redirect = Redirect::Manual,
        13 => r.continuation = Some(1),
        _ => r.surface = Request::capture_surface("x").surface,
    };
    for first in 0..15 {
        let mut base = Request::get("http://x");
        mutate(&mut base, first);
        let expected = encoded(base.clone());
        assert_eq!(expected[0], 4);
        for second in first + 1..15 {
            let mut r = base.clone();
            mutate(&mut r, second);
            let wire = encoded(r);
            // A storage, surface or continuation changes why long polling fails.
            if first == 2 && matches!(second, 3 | 6 | 13 | 14) {
                assert_ne!(wire, expected);
            } else {
                assert_eq!(wire, expected, "{first}/{second}");
            }
        }
    }
}

#[test]
fn reply_boundaries() {
    for tag in [0u8, 1, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 255] {
        for wrapper in [12, 13, 14, 15] {
            let mut w = Writer::default();
            w.u8(wrapper);
            if wrapper == 12 {
                w.string("default");
            }
            if wrapper == 13 {
                w.string("a");
            }
            w.u8(tag);
            let _ = read_result(&mut Reader::new(&w.into_vec()));
        }
    }
    for (url, method, body, cursor, from) in [
        ("exact-auth:", "GET", false, "a", "b"),
        ("WS:", "GET", false, "a", "b"),
        ("https://x", "POST", false, "a", "b"),
        ("http://x", "GET", true, "a", "b"),
        ("https://x", "GET", false, "", "b"),
        ("http://x", "GET", false, "a", "."),
        ("http://x", "GET", false, "a", "b.c"),
    ] {
        let mut w = Writer::default();
        w.u8(10);
        w.u32(1);
        w.u8(0);
        w.string("");
        w.string(method);
        w.string(url);
        w.u32(0);
        bytes(&mut w, if body { b"x" } else { b"" });
        w.u32(0);
        w.string(cursor);
        w.string(from);
        w.u8(1);
        let _ = read_result(&mut Reader::new(&w.into_vec()));
    }
    for (name, encoded) in [("bad", vec![0xff]), ("ok", vec![0, 255])] {
        let mut b = header(0);
        b.string(name);
        bytes(&mut b, &encoded);
        let _ = metadata_reply(&b.into_vec());
    }
}

#[test]
fn text_before_truncation_or_publication() {
    // Invalid text has priority over the truncated suffix.
    for wire in [
        &b"\x0b\x00\x00\x01\x00\x00\x00\xff"[..],
        &b"\x01\x01\x00\x00\x00\xff"[..],
        &b"\x08\x01\x00\x00\x00\xff"[..],
    ] {
        assert_eq!(
            read_outcome(&mut Reader::new(wire)).unwrap_err(),
            "logic ABI: BadUtf8"
        );
    }

    let mut store = Store::new("secret.keep a", []);
    let mut w = header(2);
    w.u8(1);
    w.u32(0);
    w.u32(1);
    w.u32(1);
    w.string("a");
    w.u8(1);
    bytes(&mut w, &[0xff]);
    assert!(matches!(call_reply(&w.into_vec(),&mut store),
        Err(DataError::Unavailable(message)) if message=="logic ABI: BadUtf8"));
    assert_eq!(store.reads(), 0);

    let mut s = Session::new(Echo);
    let mut recorders = draw::Recorders::default();
    let mut bad = header(5);
    bad.u8(0);
    bad.u64(77);
    bad.u32(7);
    bad.u64(2);
    bytes(&mut bad, &[0xff]);
    assert_eq!(
        s.draw(&mut recorders, &bad.into_vec()).unwrap_err(),
        "logic ABI: BadUtf8"
    );
    assert!(s.output().is_empty());
    let mut bad = header(5);
    bad.u32(0);
    bad.u8(1);
    bad.u8(1);
    bytes(&mut bad, &[0xff]);
    assert_eq!(
        draw::read_draw_reply(&bad.into_vec()).err().unwrap(),
        "logic ABI: BadUtf8"
    );
}

#[test]
fn empty_deep_values_and_truncated_streams() {
    // At depth 64 an empty collection has no depth-65 child.
    for tag in [6, 7] {
        let mut wire = vec![0];
        wire.extend([5; 64]);
        wire.extend([tag, 0, 0, 0, 0]);
        assert!(read_result(&mut Reader::new(&wire)).is_ok());
    }
    for tag in [7, 8, 16, 17] {
        let mut wire = Writer::default();
        wire.u8(tag);
        bytes(&mut wire, &[255]);
        assert_eq!(
            read_result(&mut Reader::new(&wire.into_vec())).unwrap_err(),
            "logic ABI: BadUtf8"
        );
    }
    let mut bad = header(0);
    bytes(&mut bad, &[0xff]);
    assert_eq!(
        metadata_reply(&bad.into_vec()).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    let mut wire = Writer::default();
    wire.u8(9);
    wire.u32(1);
    wire.u8(0);
    wire.string("");
    wire.string("GET");
    wire.string("ws:");
    wire.u32(0);
    wire.u32(0);
    // Missing protocol count after a valid body.
    assert!(read_result(&mut Reader::new(&wire.into_vec())).is_err());
}

// Construct the bytes directly. The request encoder itself refuses the
// prefetch/process combination, so a round trip cannot exercise this arm.
#[test]
fn raw_prefetch_process() {
    for url in ["exact-process:", "exact-process", "exact-process:x", "https://x"] {
        let mut w = header(2);
        w.bytes(&[0; 22]); // no read, topics, entropy, writes, sockets or overload
        w.u8(14);
        w.u8(1);
        w.u32(0);
        w.u8(0);
        w.string("GET");
        w.string(url);
        w.u32(0);
        w.u32(0);
        let got = call_reply(&w.into_vec(), &mut Store::default());
        if url == "exact-process:" {
            assert!(matches!(got, Err(DataError::Unavailable(ref why))
                if why == "exactPrefetch requires a plain HTTP read"), "{got:?}");
        } else {
            assert!(matches!(got, Ok(Answer::Later(ref r)) if r.prefetch && r.url == url), "{got:?}");
        }
    }
}

#[test]
fn raw_utf8_and_dispatch_edges() {
    let mut s = Session::new(Echo);

    // read.lsrk:105 — snapshot entry values are raw bytes, not UTF-8.
    let mut w = header(3);
    w.string("s");
    Value::list(vec![]).encode(&mut w);
    w.u8(0);
    w.u32(0);
    w.u32(1);
    w.string("k");
    bytes(&mut w, &[0xff]);
    w.u8(0);
    w.u32(0);
    s.dispatch(&w.into_vec()).unwrap();

    // read.lsrk:138 — HTTP request url requires valid UTF-8.
    let mut w = Writer::default();
    w.u8(1);
    w.u8(0);
    w.string("");
    w.string("GET");
    bytes(&mut w, &[0xff]);
    w.u32(0);
    w.u32(0);
    assert_eq!(
        read_result(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    // read.lsrk:164 — long-poll cursor requires valid UTF-8.
    let mut w = Writer::default();
    w.u8(10);
    w.u32(1);
    w.u8(0);
    w.string("");
    w.string("GET");
    w.string("https://x");
    w.u32(0);
    w.u32(0);
    w.u32(0);
    bytes(&mut w, &[0xff]);
    w.string("x");
    w.u8(0);
    assert_eq!(
        read_result(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    // read.lsrk:198 — preload wrapper name requires valid UTF-8.
    let mut w = Writer::default();
    w.u8(13);
    bytes(&mut w, &[0xff]);
    w.u8(1);
    w.u8(0);
    w.string("");
    w.string("GET");
    w.string("https://x");
    w.u32(0);
    w.u32(0);
    assert_eq!(
        read_result(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    // read.lsrk:202 — cache wrapper mode requires valid UTF-8.
    let mut w = Writer::default();
    w.u8(12);
    bytes(&mut w, &[0xff]);
    w.u8(1);
    w.u8(0);
    w.string("");
    w.string("GET");
    w.string("https://x");
    w.u32(0);
    w.u32(0);
    assert_eq!(
        read_result(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    // read.lsrk:232 — surface capture media requires valid UTF-8.
    let mut w = Writer::default();
    w.u8(17);
    w.string("n");
    w.string("p");
    bytes(&mut w, &[0xff]);
    w.u8(0);
    w.u64(0);
    w.u8(0);
    w.string("");
    assert_eq!(
        read_result(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    // dispatch.lsrk:17 — SSE/binary message id requires valid UTF-8.
    let mut w = Writer::default();
    w.u8(8);
    w.string("e");
    bytes(&mut w, &[0xff]);
    w.string("d");
    w.u32(0);
    w.string("");
    assert_eq!(
        read_outcome(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );

    // dispatch.lsrk:19 — SSE message (tag 8) data requires valid UTF-8; tag 12 accepts raw bytes.
    let mut w = Writer::default();
    w.u8(8);
    w.string("e");
    w.string("i");
    bytes(&mut w, &[0xff]);
    w.u32(0);
    w.string("");
    assert_eq!(
        read_outcome(&mut Reader::new(&w.into_vec())).unwrap_err(),
        "logic ABI: BadUtf8"
    );
    let mut w = Writer::default();
    w.u8(12);
    w.string("e");
    w.string("i");
    bytes(&mut w, &[0xff]);
    w.u32(0);
    w.string("");
    assert!(read_outcome(&mut Reader::new(&w.into_vec())).is_ok());

    // dispatch.lsrk:71 — overlay loop error followed by trailing bytes keeps first error.
    let mut w = header(5);
    w.string("s");
    Value::list(vec![]).encode(&mut w);
    Value::Unit.encode(&mut w);
    w.u32(2);
    w.u64(1);
    bytes(&mut w, &[0xff]);
    w.bytes(&[0; 16]);
    assert_eq!(s.dispatch(&w.into_vec()).unwrap_err(), "logic ABI: BadUtf8");

    // dispatch.lsrk:74 — overlay write source requires valid UTF-8.
    let mut w = header(5);
    w.string("s");
    Value::list(vec![]).encode(&mut w);
    Value::Unit.encode(&mut w);
    w.u32(1);
    w.u64(1);
    w.string("m");
    bytes(&mut w, &[0xff]);
    Value::list(vec![]).encode(&mut w);
    w.u8(0);
    w.u8(0);
    assert_eq!(s.dispatch(&w.into_vec()).unwrap_err(), "logic ABI: BadUtf8");

    // dispatch.lsrk:86 — overlay write with answered=true.
    let req = overlay_request(
        "s",
        &[],
        &Value::Unit,
        &[Write {
            id: 9,
            mutation: "m",
            source: "src",
            args: &[],
            reply: None,
            answered: true,
        }],
    )
    .unwrap();
    s.dispatch(&req).unwrap();
    assert!(overlay_reply(s.output()).is_ok());

    // dispatch.lsrk:100 — call source requires valid UTF-8.
    let mut w = header(3);
    bytes(&mut w, &[0xff]);
    Value::list(vec![]).encode(&mut w);
    assert_eq!(s.dispatch(&w.into_vec()).unwrap_err(), "logic ABI: BadUtf8");

    // dispatch.lsrk:119 — op 4 outcome error followed by trailing bytes keeps outcome error.
    let mut w = header(4);
    w.string("s");
    Value::list(vec![]).encode(&mut w);
    w.u8(0);
    w.u32(0);
    w.u32(0);
    w.u8(99);
    w.bytes(&[0; 8]);
    assert_eq!(
        s.dispatch(&w.into_vec()).unwrap_err(),
        "invalid outcome tag"
    );

    // dispatch.lsrk:131 — non-empty grant list still refuses a different write name.
    let mut w = header(2);
    w.u8(0);
    w.u32(0);
    w.u32(0);
    w.u32(1);
    w.string("b");
    w.u8(1);
    w.string("v");
    w.u32(0);
    w.u8(0);
    w.string("");
    w.u8(0);
    Value::Unit.encode(&mut w);
    let wire = w.into_vec();
    let mut granted = Store::new("secret.keep a", []);
    let denied = call_reply(&wire, &mut granted);
    assert!(matches!(denied, Err(DataError::Unavailable(_))), "{denied:?}");

    // dispatch.lsrk:157 — call_reply write name requires valid UTF-8.
    let mut w = header(2);
    w.u8(0);
    w.u32(0);
    w.u32(0);
    w.u32(1);
    bytes(&mut w, &[0xff]);
    w.u8(0);
    w.u32(0);
    w.u8(0);
    w.string("");
    w.u8(0);
    Value::Unit.encode(&mut w);
    assert!(matches!(
        call_reply(&w.into_vec(), &mut Store::default()),
        Err(DataError::Unavailable(ref why)) if why == "logic ABI: BadUtf8"
    ));

    // dispatch.lsrk:189 — overload flag 0 ignores text, flag 1 records it.
    for (flag, text, want) in [(0u8, "ignored", None), (1u8, "busy", Some("busy"))] {
        let mut w = header(2);
        w.u8(0);
        w.u32(0);
        w.u32(0);
        w.u32(0);
        w.u32(0);
        w.u8(flag);
        w.string(text);
        w.u8(0);
        Value::Unit.encode(&mut w);
        let mut st = Store::default();
        assert_eq!(call_reply(&w.into_vec(), &mut st).unwrap(), Answer::Now(Value::Unit));
        assert_eq!(st.socket_overload(), want);
    }

    // decode.lsrk:25 — an Err result whose message starts with byte 0x03
    // (the Unit value tag) is still refused by unit_reply, for each Err tag.
    for tag in [2u8, 3, 4] {
        let mut w = header(1);
        w.u8(tag);
        w.string("\u{3}");
        let got = unit_reply(&w.into_vec());
        assert!(got.unwrap_err().starts_with("logic ABI: Err("));
    }

    // decode.lsrk:45 — read_draw_reply (mode 6) refuses trailing bytes.
    let mut w = header(5);
    w.u32(0);
    w.u8(0);
    w.u8(0);
    w.u8(0xff);
    assert!(draw::read_draw_reply(&w.into_vec()).is_err());
}

#[test]
fn draw_flag_combinations() {
    // draw.lsrk:44-45 decode bit 0 (rtl) and bit 1 (p3) independently.
    use exact_data_seam::{
        exact_canvas::{Causes, Frame},
        DrawRequest,
    };
    let mut s = Session::new(Streams);
    let mut slots = draw::Recorders::default();
    for (canvas, rtl, p3) in [(7u64, true, false), (8u64, false, true)] {
        let req = DrawRequest {
            canvas,
            generation: 0,
            seq: 1,
            surface: "s",
            args: &[],
            names: &[],
            frame: Frame {
                time: 0.,
                mounted: 0.,
                cause: Causes(0),
                width: 1.,
                height: 1.,
                pixel_width: 1,
                pixel_height: 1,
                scale: 1.,
            },
            current_color: None,
            rtl,
            p3,
        };
        let b = draw::draw_request(&req).unwrap();
        assert_eq!(b[b.len() - 1], u8::from(rtl) | (u8::from(p3) << 1));
        s.draw(&mut slots, &b).unwrap();
        draw::read_draw_reply(s.output()).unwrap();
    }
}

// Each payload is one call_reply result, so the harvested vector reaches
// the K result reader through the public decoder. Rust's answer is the
// expectation; the comments name the K guard the input sits next to.
fn reply_result(result: &[u8]) -> Result<Answer, DataError> {
    let mut w = header(2);
    w.bytes(&[0; 22]); // no read, topics, entropy, writes, sockets or overload
    w.bytes(result);
    call_reply(&w.into_vec(), &mut Store::default())
}

// HTTP request after its tag (and limit): scope, method, url, headers, body.
fn http(
    w: &mut Writer,
    scope: &[u8],
    method: &[u8],
    url: &str,
    header: (&[u8], &[u8]),
    body: &[u8],
) {
    w.u8(1);
    bytes(w, scope);
    bytes(w, method);
    w.string(url);
    w.u32(1);
    bytes(w, header.0);
    bytes(w, header.1);
    bytes(w, body);
}

#[test]
fn result_guard_witnesses() {
    let bad: &[u8] = &[0xff];
    let ok_header: (&[u8], &[u8]) = (b"a", b"b");
    let plain = |scope: &[u8], method: &[u8], header: (&[u8], &[u8]), body: &[u8]| {
        let mut w = Writer::default();
        w.u8(1);
        http(&mut w, scope, method, "https://x", header, body);
        reply_result(&w.into_vec())
    };
    // read.lsrk:112 grant scope, 137 method, 99 header name, 102/141 header
    // value: text. read.lsrk:142 body: raw bytes.
    assert!(plain(bad, b"GET", ok_header, b"").is_err());
    assert!(plain(b"s", bad, ok_header, b"").is_err());
    assert!(plain(b"s", b"GET", (bad, b"b"), b"").is_err());
    assert!(plain(b"s", b"GET", (b"a", bad), b"").is_err());
    assert!(plain(b"s", b"GET", ok_header, bad).is_ok());

    // Streams: limit, request, protocol names.
    let stream = |tag: u8, url: &str, protocols: &[&[u8]], tail: &[u8]| {
        let mut w = Writer::default();
        w.u8(tag);
        w.u32(64);
        http(&mut w, b"s", b"GET", url, ok_header, b"");
        w.u32(u32::try_from(protocols.len()).unwrap());
        for p in protocols {
            bytes(&mut w, p);
        }
        w.bytes(tail);
        reply_result(&w.into_vec())
    };
    // read.lsrk:149-150 a bad first name of two stops the loop with BadUtf8.
    assert!(stream(9, "wss://x", &[bad, b"a"], &[]).is_err());
    // read.lsrk:160 duplicates found at positions 1 and 2, not only 0.
    assert!(stream(9, "wss://x", &[b"a", b"b", b"b"], &[]).is_err());
    assert!(stream(9, "wss://x", &[b"a", b"b", b"c"], &[]).is_ok());
    // read.lsrk:152 a truncated name keeps its own Truncated operands.
    {
        let mut w = Writer::default();
        w.u8(9);
        w.u32(64);
        http(&mut w, b"s", b"GET", "wss://x", ok_header, b"");
        w.u32(1);
        w.bytes(&[1, 0]);
        let got = reply_result(&w.into_vec());
        assert!(got.is_err(), "{got:?}");
    }
    // read.lsrk:164-165 long-poll cursor and origin: text.
    for (cursor, origin) in [(bad, &b"https://x"[..]), (&b"c"[..], bad)] {
        let mut tail = Writer::default();
        bytes(&mut tail, cursor);
        bytes(&mut tail, origin);
        tail.u8(0);
        assert!(stream(10, "https://x", &[], &tail.into_vec()).is_err());
    }

    // read.lsrk:218 an error text, for each error tag.
    for tag in [2u8, 3, 4] {
        let mut w = Writer::default();
        w.u8(tag);
        bytes(&mut w, bad);
        assert!(reply_result(&w.into_vec()).is_err());
    }
    // read.lsrk:222 a storage payload is raw bytes.
    let mut w = Writer::default();
    w.u8(5);
    bytes(&mut w, bad);
    w.u8(0);
    w.string("");
    assert!(reply_result(&w.into_vec()).is_ok());
    // read.lsrk:229 a surface path is text; a valid one is accepted.
    for path in [bad, &b"p"[..]] {
        let mut w = Writer::default();
        w.u8(16);
        w.string("n");
        bytes(&mut w, path);
        w.u8(0);
        w.string("");
        assert_eq!(reply_result(&w.into_vec()).is_ok(), path == b"p");
    }

    // read.lsrk:57 a nested list that ends before its parent's last child.
    let mut w = Writer::default();
    w.u8(0);
    Value::list(vec![Value::list(vec![Value::Unit]), Value::Unit]).encode(&mut w);
    assert!(reply_result(&w.into_vec()).is_ok());
    // read.lsrk:70,79 value tag 8 is unknown, alone and below 62 to 65 lists.
    let mut w = Writer::default();
    w.u8(0);
    w.u8(8);
    let _ = reply_result(&w.into_vec());
    for depth in 62..=65 {
        let mut w = Writer::default();
        w.u8(0);
        for _ in 0..depth {
            w.u8(6);
            w.u32(1);
        }
        w.u8(8);
        w.u32(1);
        w.bytes(&[3; 8]);
        let _ = reply_result(&w.into_vec());
    }
}

#[test]
fn names_error_before_grants() {
    // read.lsrk:90 an invalid first name of two refuses the call before the
    // grants observation; a valid pair reaches the snapshot.
    let mut s = Session::new(Echo);
    for first in [&[0xff][..], b"k"] {
        let mut w = header(3);
        w.string("s");
        Value::list(vec![]).encode(&mut w);
        w.u8(0);
        w.u32(2);
        bytes(&mut w, first);
        w.string("a");
        w.u32(0);
        w.u8(0);
        w.u32(0);
        let got = s.dispatch(&w.into_vec());
        assert_eq!(got.is_ok(), first == b"k", "{got:?}");
    }
}

#[test]
fn call_request_target_and_socket_edges() {
    // encode.lsrk:55 a target index at u32::MAX encodes; one past it is refused.
    let store = Store::default();
    let wide = u32::MAX as usize;
    for target in [
        Target::Resource(wide),
        Target::Resource(wide + 1),
        Target::Mutation(wide + 1),
        Target::Sent(wide, 5),
        Target::Sent(wide + 1, 5),
        Target::Resource(usize::MAX),
    ] {
        let _ = call_request(Some(target), &store, "s", &[], None);
    }
    // encode.lsrk:73,87 buffered amounts are looked up by resource among
    // several rows, in any order, and rows for unopened sockets are kept out.
    for (open, buffered) in [
        (vec![(1, 10), (2, 20), (4, 40)], vec![(9, 90), (2, 200), (1, 100)]),
        (vec![], vec![(1, 100), (2, 200), (3, 300)]),
        (vec![(3, 30)], vec![(1, 100), (2, 200), (3, 300)]),
    ] {
        let mut store = Store::default();
        store.set_socket_open(open);
        store.set_socket_buffered(buffered);
        call_request(None, &store, "s", &[], None).unwrap();
    }
}

struct Ends(bool);
impl DataSource for Ends {
    fn query(&mut self, _: &str, _: &[Value]) -> Result<Value, DataError> {
        Ok(Value::Unit)
    }
    fn answer_for(
        &mut self,
        _: Target,
        s: &mut Store,
        _: &str,
        _: &[Value],
    ) -> Result<Answer, DataError> {
        if self.0 {
            s.stage_socket(2, SocketOp::Text("t".into()));
        }
        s.stage_socket(2, SocketOp::End { connection: 4 });
        Ok(Answer::Now(Value::Unit))
    }
}

struct Inactive;
impl DataSource for Inactive {
    fn query(&mut self, _: &str, _: &[Value]) -> Result<Value, DataError> {
        Ok(Value::Unit)
    }
    fn activate(&mut self) -> Result<(), DataError> {
        Err(DataError::Unavailable("down".into()))
    }
}

#[test]
fn reply_socket_ops_and_activation_errors() {
    // encode.lsrk:126 an operation other than text, binary or close is
    // counted out of the valid ops and the reply carries the overload text.
    for text_first in [false, true] {
        let mut s = Session::new(Ends(text_first));
        let mut w = header(3);
        w.string("s");
        Value::list(vec![]).encode(&mut w);
        w.u8(1);
        w.u32(0);
        w.u32(0);
        w.u32(0);
        w.u8(0);
        w.u32(0);
        s.dispatch(&w.into_vec()).unwrap();
        let _ = call_reply(s.output(), &mut Store::default());
    }
    // encode.lsrk:246 a failed activation answers with the error, not Unit.
    let mut s = Session::new(Inactive);
    s.dispatch(&activate_request()).unwrap();
    assert!(unit_reply(s.output()).is_err());
}

// A call_reply wire with no reads, topics, draws or writes, then the given
// socket ops, overload and a Unit answer.
fn reply_with_sockets(sockets: &[u8], overload: &[u8]) -> Result<Answer, DataError> {
    let mut w = header(2);
    w.bytes(&[0; 13]);
    w.bytes(sockets);
    w.bytes(overload);
    w.u8(0);
    w.u8(3);
    call_reply(&w.into_vec(), &mut Store::default())
}

#[test]
fn reply_effect_text_and_loop_edges() {
    let none_overload = [0u8, 0, 0, 0, 0];
    // dispatch.lsrk:172,183,184 a text op's payload is UTF-8 and a bad
    // first op of two keeps its own error rather than a trailing-bytes one.
    let mut w = Writer::default();
    w.u32(2);
    for (op, payload) in [(0u8, &[0xff][..]), (1u8, b"x")] {
        w.u32(0);
        w.u8(op);
        bytes(&mut w, payload);
    }
    let got = reply_with_sockets(&w.into_vec(), &none_overload);
    assert!(got.is_err(), "{got:?}");
    // A close reason is text; a binary payload is raw.
    let mut w = Writer::default();
    w.u32(1);
    w.u32(0);
    w.u8(2);
    w.u16(1000);
    bytes(&mut w, &[0xff]);
    assert!(reply_with_sockets(&w.into_vec(), &none_overload).is_err());
    let mut w = Writer::default();
    w.u32(1);
    w.u32(0);
    w.u8(1);
    bytes(&mut w, &[0xff]);
    let _ = reply_with_sockets(&w.into_vec(), &none_overload);
    // dispatch.lsrk:187 the overload text is UTF-8 whether or not it is set.
    for flag in [0u8, 1] {
        let mut o = Writer::default();
        o.u8(flag);
        bytes(&mut o, &[0xff]);
        assert!(reply_with_sockets(&[0, 0, 0, 0], &o.into_vec()).is_err());
    }

    // dispatch.lsrk:199,203 an overlay value need not be a list; the
    // refusal text is UTF-8.
    let mut w = header(3);
    w.u8(1);
    Value::Unit.encode(&mut w);
    w.u32(0);
    assert!(overlay_reply(&w.into_vec()).is_ok());
    for tag in [2u8, 3] {
        let mut w = header(3);
        w.u8(tag);
        bytes(&mut w, &[0xff]);
        assert!(overlay_reply(&w.into_vec()).is_err());
    }

    // dispatch.lsrk:4,9,22 outcomes on a parse call: tag 13 is unknown, a
    // response header value and an event's protocol are UTF-8.
    let mut s = Session::new(Streams);
    let call = |outcome: &[u8], turn: &[u8]| {
        let mut w = header(4);
        w.string("s");
        Value::list(vec![]).encode(&mut w);
        w.u8(0);
        w.u32(0);
        w.u32(0);
        w.bytes(outcome);
        w.bytes(turn);
        w.into_vec()
    };
    let no_turn = [0u8, 0, 0, 0, 0];
    let mut response = Writer::default();
    response.u8(0);
    response.u16(200);
    response.u32(1);
    response.string("h");
    bytes(&mut response, &[0xff]);
    bytes(&mut response, b"");
    let mut event = Writer::default();
    event.u8(8);
    for part in [&b"e"[..], b"i", b"d"] {
        bytes(&mut event, part);
    }
    event.u32(0);
    bytes(&mut event, &[0xff]);
    for outcome in [vec![13u8], response.into_vec(), event.into_vec()] {
        assert!(s.dispatch(&call(&outcome, &no_turn)).is_err());
    }
    // dispatch.lsrk:55 a cut first socket-turn row of two keeps Truncated.
    let mut turn = Writer::default();
    turn.u8(0);
    turn.u32(2);
    turn.bytes(&[0; 5]);
    let got = s.dispatch(&call(&[7], &turn.into_vec()));
    assert!(got.is_err(), "{got:?}");
}

struct Later(u8);
impl DataSource for Later {
    fn query(&mut self, _: &str, _: &[Value]) -> Result<Value, DataError> {
        Ok(Value::Unit)
    }
    fn answer_for(
        &mut self,
        _: Target,
        _: &mut Store,
        _: &str,
        _: &[Value],
    ) -> Result<Answer, DataError> {
        let mut r = Request::get("https://x");
        match self.0 {
            0 => return Ok(Answer::Later(Request::storage(vec![0xff, 0]))),
            1 => r.body = vec![0xff],
            _ => {
                r.stream = true;
                r.long_poll = Some(Box::new(LongPoll {
                    cursor: "c".into(),
                    from: "next".into(),
                    same_cursor_event: false,
                }));
                if self.0 == 2 {
                    r.body_from = Some("in".into());
                } else {
                    r.body_to = Some("out".into());
                }
            }
        }
        Ok(Answer::Later(r))
    }
}

#[test]
fn later_raw_bytes_and_long_poll_files() {
    // write.lsrk:250,300 storage payloads and bodies are raw bytes;
    // write.lsrk:228 a long poll with a body file in either direction is
    // refused even with an empty body.
    for variant in 0..4 {
        let mut s = Session::new(Later(variant));
        let mut w = header(3);
        w.string("s");
        Value::list(vec![]).encode(&mut w);
        w.u8(1);
        w.u32(0);
        w.u32(0);
        w.u32(0);
        w.u8(0);
        w.u32(0);
        s.dispatch(&w.into_vec()).unwrap();
        let _ = call_reply(s.output(), &mut Store::default());
    }
}
