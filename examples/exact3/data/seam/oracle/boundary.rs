use super::*;
use listen::*;
use local_network::{Reach, State};

pub fn harvest() {
    fn deny(_: &str) -> Result<(), String> {Err("line 1: no link".to_owned())}
    for spec in [
        "", " # only\r\n  \n", "env.launch FLAG\nnet.listen unix:/tmp",
        "secret.keep key user-presence optional apple.orWatch\nsecret.keep token",
        "net.fetch https://x.test\nnet.fetch https://x.test",
        "\n# ignored\nenv.launch bad\nunknown line\nnet.listen bad",
        "process.spawn foo\nprocess.spawn path:sh\nsecret.hold token\nsecret.keep token",
        "doc.keep\n  net.fetch https:\nsecret.keep key\nenv.launch EXACT_HOST"
    ] {
        for (link,validator) in [None,Some(grants::validate as fn(&str)->Result<(),String>),Some(deny)].into_iter().enumerate(){
            let value=match grants::parse_with(spec,validator){
                Ok(parsed)=>{
                    for line in parsed.lines(){
                        let name=grants::parse(line).ok().and_then(|g|g.secrets().next());
                        let span=name.map_or(0,|n|(((n.as_ptr() as usize-line.as_ptr() as usize) as u64)<<32)|n.len() as u64);
                        println!("seam_grants_word(line: {},launch: false)=={span}",lit(line));
                    }
                    parsed.lines().join("\n")
                }
                Err(errors)=>grants::refusal(&errors)
            };
            bytes(format!("seam_test_grant_scan(spec: {},link: {link},edit dst: buf.as_mut_slice())",lit(spec)),value.as_bytes());
        }
    }
    for (name, v) in [
        ("API_BASE_URL", "http://launch.test"),
        ("FROM_FILE", "A"),
        ("EMPTY", ""),
        ("UNSET", ""),
        ("EXACT_HOST", "x"),
        ("lower", "y"),
        ("", ""),
        ("1A", ""),
    ] {
        if !name.is_empty() && name != "UNSET" {
            std::env::set_var(name, v);
        }
        if name == "UNSET" {
            std::env::remove_var(name)
        }
        let result = launch_env::value(name);
        println!(
            "seam_test_launch(name: {},value: {},present: {})",
            lit(name),
            lit(v),
            result.is_some()
        );
    }
    for origin in [
        CallOrigin::Device,
        CallOrigin::Wake,
        CallOrigin::Tool,
        CallOrigin::Action,
        CallOrigin::App,
    ] {
        for state in [State::Granted, State::Prompt, State::Denied, State::Unknown] {
            for risk in [true, false] {
                let v = Reach {
                    origin,
                    substitute: Some(state),
                }
                .refusal(risk);
                let code = match v {
                    None => 0,
                    Some("person-required") => 1,
                    Some("local network access is denied") => 2,
                    _ => panic!(),
                };
                println!(
                    "seam_local_network_refusal(origin: {},substitute: {},launch: 1,risk: {risk})=={code}",
                    origin as u32 + 1,
                    state as u32 + 1
                );
            }
        }
    }
    for host in [
        "192.168.1.40",
        "wled-a1b2c3.local",
        "169.254.169.254",
        "[::ffff:169.254.169.254]",
        "[::ffff:a9fe:a9fe]",
        "[fd00:ec2::254]",
        "127.0.0.1",
        "example.test",
    ] {
        println!(
            "seam_local_network_static_risk({})=={}",
            lit(host),
            Reach::static_risk(host)
        );
    }
    let d = Listen::default();
    println!(
        "seam_test_listener(takeover: {},timed: {},timeout: {},lines: {},connections: {})",
        d.takeover,
        d.first_line_timeout_ms.is_some(),
        d.first_line_timeout_ms.unwrap_or_default(),
        d.max_line_bytes,
        d.max_connections
    );
    let reader: ListenReader = std::sync::Arc::new(|t| {
        (t == 10).then(|| ListenView {
            address: "unix:/x".into(),
            connections: vec![ConnectionView {
                id: 4,
                received: 7,
                sent: 9,
            }],
        })
    });
    for ticket in [9, 10] {
        let view = reader(ticket);
        let present = view.is_some();
        let v = view.unwrap_or_default();
        let c = v.connections.first().cloned().unwrap_or_default();
        println!(
            "seam_test_listener_view(ticket: {ticket},present: {present},address: {},id: {},received: {},sent: {})",
            lit(&v.address),
            c.id,
            c.received,
            c.sent
        );
    }
    for (kind, names) in [
        (
            "end",
            [
                EndReason::Peer,
                EndReason::App,
                EndReason::Timeout,
                EndReason::Overflow,
            ]
            .map(EndReason::name),
        ),
        (
            "standing",
            [
                Standing::default(),
                Standing::Waiting,
                Standing::Listening,
                Standing::Displaced,
            ]
            .map(Standing::name),
        ),
    ] {
        for (i, name) in names.iter().enumerate() {
            bytes(
                format!(
                    "seam_listen_{kind}_name(id: {},edit dst: buf.as_mut_slice())",
                    i + 1
                ),
                name.as_bytes(),
            );
            println!("seam_listen_{kind}_parse({})=={}", lit(name), i + 1);
        }
        println!("seam_listen_{kind}_parse({})==0", lit("?"));
    }
    for s in [
        "unix:/tmp/a.sock",
        "unix:",
        "unix:/.",
        "unix:/",
        &format!("unix:/{}", "x".repeat(SUN_PATH - 1)),
        "tcp://127.0.0.1:1",
        "unix:a.sock",
        "unix:/tmp/a\0b",
        "unix:/tmp/../a",
        "unix:/tmp/",
        &format!("unix:/{}", "x".repeat(SUN_PATH)),
        &format!("unix:/{}", "x".repeat(SUN_PATH - 2)),
    ] {
        let code = match unix_path(s) {
            Ok(_) => 0,
            Err(e) if e.contains("address") => 1,
            Err(e) if e.contains("absolute") => 2,
            Err(e) if e.contains("NUL") => 3,
            Err(e) if e.contains("at most") => 4,
            Err(_) => 5,
        };
        bytes(
            format!(
                "seam_listen_error(code: {code},s: {},sun_path: {SUN_PATH},edit dst: buf.as_mut_slice())",
                lit(s)
            ),
            unix_path(s).err().unwrap_or_default().as_bytes(),
        );
        println!(
            "seam_listen_unix_path(address: {},sun_path: {SUN_PATH})=={code}",
            lit(s)
        );
    }
    for s in [
        "net.listen unix:",
        "net.listen unix:/tmp/t3",
        "net.listen tcp://127.0.0.1",
        "net.listen unix:relative",
        "net.listen unix:/a\0b",
        "net.listen unix:/",
        "net.listen unix:x",
        "net.listen unix:/a/",
        "net.listen unix:/a //",
        "net.listen unix:/a b",
        "net.listen unix:/tmp",
    ] {
        if let Some(e) = grant_refusal(s) {
            bytes(
                format!(
                    "seam_listen_error(code: 6,s: {},sun_path: {SUN_PATH},edit dst: buf.as_mut_slice())",
                    lit(s)
                ),
                e.as_bytes(),
            );
        }
        let p = grant_prefix(s)
            .map(|p| (((p.as_ptr() as usize - s.as_ptr() as usize) as u64) << 32) | p.len() as u64)
            .unwrap_or(0);
        println!("seam_listen_grant_prefix({})=={p}", lit(s));
        println!(
            "seam_listen_grant_refusal({})=={}",
            lit(s),
            grant_refusal(s).is_some()
        );
    }
    let spec = "net.fetch https:\nnet.listen unix:/tmp/t3";
    let any = "net.listen unix:";
    let narrow = "net.listen unix:/tmp/t3";
    for (s, scope, path, rewrite) in [
        (spec, None, "/private/tmp/t3/a.sock", true),
        (spec, None, "/private/tmp/t3", true),
        (spec, None, "/private/tmp/t30/a.sock", true),
        (spec, None, "/tmp/t3/a.sock", true),
        (any, None, "/x/y", false),
        (spec, Some(any), "/x", false),
        (spec, Some(narrow), "/tmp/t3/a", false),
    ] {
        let resolve = |p: &str| {
            if rewrite {
                p.replace("/tmp", "/private/tmp")
            } else {
                p.to_owned()
            }
        };
        let expected = admitting(s, scope, path, resolve).unwrap_or("");
        println!(
            "seam_test_listen(spec: {},scope: {},path: {},real: {},expected: {},scoped: {})",
            lit(s),
            lit(scope.unwrap_or(s)),
            lit(path),
            lit(resolve("/tmp/t3")),
            lit(expected),
            scope.is_some()
        );
    }
    for (ms, b, n) in [
        (None, 65536, 16),
        (None, 0, 0),
        (None, 1048576, 0),
        (Some(1), 1048576, 64),
        (Some(0), 65536, 16),
        (Some(600001), 65536, 16),
        (Some(600000), 65536, 16),
        (None, 1048577, 16),
        (None, 65536, 65),
        (None, 65536, 64),
    ] {
        let opts = Listen {
            first_line_timeout_ms: ms,
            max_line_bytes: b,
            max_connections: n,
            ..Listen::default()
        };
        let code = match opts.refusal() {
            None => 0,
            Some(w) if w.contains("firstLine") => 1,
            Some(w) if w.contains("maxLine") => 2,
            _ => 3,
        };
        if let Some(e) = opts.refusal() {
            bytes(
                format!(
                    "seam_listen_error(code: {},s: {},sun_path: {SUN_PATH},edit dst: buf.as_mut_slice())",
                    code + 6,
                    lit("")
                ),
                e.as_bytes(),
            );
        }
        println!(
            "seam_listen_refusal(timed: {},ms: {},bytes: {b},connections: {n})=={code}",
            ms.is_some(),
            ms.unwrap_or(0)
        );
    }
    for s in [
        "net.fetch https:\nenv.launch API_BASE_URL\nenv.launch PICTURES",
        "fs.read doc:/\ndoc.keep",
        "process.spawn path:ssh\nenv.read login:PATH\nsecret.hold ssh.password\nfs.read home:/.ssh",
        "browser.automation\nnet.fetch https://a.test",
        "fs.read app:/data\nsurface.read world\ndevice.microphone p\nruntime.allow-jit Helpers/node/bin/node\nsurface.write world\nauth.session https://x.test\nauth.callback a.b:/c",
    ] {
        bytes(
            format!(
                "seam_request_io_grants(spec: {},edit dst: buf.as_mut_slice())",
                lit(s)
            ),
            io_grants(s).as_bytes(),
        );
    }
    for url in [
        "https://example.com/f?token=t#x",
        "https://example.com/@id001",
        "https://id001:secret@example.com/f?x",
        "https://id001@example.com",
        "https://a@b:secret@example.com/f",
        "HTTPS://id001:secret@example.com",
        "https:id001:secret@example.com/f",
        "https:\\\\id001:secret@example.com/",
        "https://al\tice:sec\nret@example.com/",
        "https://example.com\\@evil.com/",
        "example.com/f",
    ] {
        let (s, hidden) = grants::redacted(url);
        println!(
            "seam_grants_redacted(url: {},edit dst: buf.as_mut_slice())=={} and gr_eq(a: buf.as_slice().take({}),b: {})",
            lit(url),
            ((hidden as u64) << 32) + s.len() as u64,
            s.len(),
            lit(s)
        );
    }
    let grant = |spec: &str, scope: Option<&str>, url: &str| {
        let expected = grants::admitting(spec, scope, url).unwrap_or("");
        println!(
            "seam_test_grant(spec: {},scope: {},url: {},expected: {},scoped: {})",
            lit(spec),
            lit(scope.unwrap_or(spec)),
            lit(url),
            lit(expected),
            scope.is_some()
        );
    };
    let s = "net.fetch HTTPS:\nnet.websocket wss://feed.example\nnet.websocket ws:";
    for url in [
        "https://10.0.0.1:8443/x",
        "ws://127.0.0.1:3773/ws",
        "wss://feed.example/s",
        "wss://other.example/s",
        "http://127.0.0.1/",
    ] {
        grant(s, None, url)
    }
    for scope in [
        "net.fetch HTTPS:",
        "net.websocket ws:",
        "net.websocket ws://a",
    ] {
        grant(s, Some(scope), "ws://127.0.0.1/")
    }
    grant(
        "net.fetch https://good.example\nnot.a.valid.grant ???",
        None,
        "https://good.example/api",
    );
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("RUST_TREE"),
        "/grants/tests/fixtures/grants.json"
    )))
    .unwrap();
    for case in fixtures.as_array().unwrap() {
        let s = case["spec"].as_str().unwrap();
        if s.starts_with("net.websocket ") && s.contains("://*.") {
            for probe in case["websocket"].as_array().into_iter().flatten() {
                grant(s, None, probe[0].as_str().unwrap())
            }
        }
    }
    let admitted = "surface.read world\nsurface.write world\nsurface.read map";
    for (restore, scope, mixed) in [
        (false, None, false),
        (true, None, false),
        (false, Some("surface.read map"), false),
        (
            false,
            Some("surface.read world\nsurface.write other"),
            false,
        ),
        (false, Some("surface.read world\nsurface.write other"), true),
    ] {
        let mut q = if restore {
            Request::restore_surface("world", vec![])
        } else {
            Request::capture_surface("world")
        };
        q.grants = scope.map(String::from);
        if mixed {
            q.storage = Some(vec![])
        }
        let reason = match q.check_surface_grant(admitted) {
            Ok(()) => 0,
            Err(e) if e.contains("multiple") => 2,
            Err(e) if e.contains("exceeds") => 3,
            Err(_) => 4,
        };
        println!(
            "seam_request_surface(f: {},method: {},url: {},name: {},admitted: {},scope: {},scoped: {},restore: {restore},edit dst: buf.as_mut_slice())=={reason}",
            wire::flags(&q),
            lit(&q.method),
            lit(&q.url),
            lit("world"),
            lit(admitted),
            lit(scope.unwrap_or(admitted)),
            scope.is_some()
        );
    }
}

pub fn codecs() {
    for s in [r#"{"x":-0}"#, r#"{"x":0}"#, r#"{"x":1.5}"#, r#"{"x":1e3}"#,
              r#"{"x":2,"x":3}"#, r#"{"x":""}"#, r#"{"y":4}"#, r#"{"x":1e}"#] {
        let number=encoding::field_num(s,"x");
        let n=number.unwrap_or_default();
        println!("seam_test_field_number(s: {},present: {},nan: {},bits: {})",
            lit(s),number.is_some(),n.is_nan(),n.to_bits());
    }
    for n in [-0.0,0.0,1.5,-1.0,0.00001,1e-7,999999999999999.,1e15,1e30,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::MAX,f64::from_bits(1)]{
        let rendered=encoding::num(n).to_string();
        bytes(format!("seam_encoding_number(bits: {},edit dst: buf.as_mut_slice())",n.to_bits()),rendered.as_bytes());
    }
    for s in [
        "", "AQ==", "A", "AQ=====", "AB==", "A=Q=", "AQ", "AQI", "AB", "AQI=", "++++", "////",
        "AQ===", "AQ=", "AAAAA",
    ] {
        let val = encoding::unbase64(s);
        println!(
            "seam_test_codec(s: {},expected: {},valid: {})",
            lit(s),
            lit(val.as_deref().unwrap_or_default()),
            val.is_some()
        );
    }
    for s in ["a", "x\0\n\r\t\u{8}\u{c}雪", r#""\"#] {
        let mut quoted = String::new();
        encoding::quote(s, &mut quoted);
        bytes(
            format!(
                "seam_encoding_quote(s: {},edit dst: buf.as_mut_slice())",
                lit(s)
            ),
            quoted.as_bytes(),
        );
    }
    for text in [r#""k":true"#,r#"{}"k":true"#,r#"}"k":true"#,r#"{"k":true}"#,r#"{"nested":{"k":true}}"#] {
        println!("seam_encoding_bool(s: {},key: {})=={}",lit(text),lit("k"),encoding::field_bool(text,"k"));
    }
    for s in [
        r#""a":1,"a":2"#,
        r#"{"a":1,"a":2}"#,
        r#"{"url":"https://good.example/auth","url":"https://evil.example/steal","callback":"myapp:/cb","state":"s1"}"#,
        r#"{"url":"\ud83d\ude00","nested":{"url":"x"}}"#,
        r#"{"a":1,"\u0061":2}"#,
        r#"{"url":"\q","ok":true}"#,
        r#"{"url":"\u+061"}"#,
        r#"{"url":"\u+fff\u+000"}"#,
        r#"{"url":"\u-061"}"#,
        r#"{"url":"\u+g00"}"#,
        r#"{"url":"\u+0g0"}"#,
        r#"{"url":"\u+00g"}"#,
        r#"{"\u+061":"x"}"#,
        r#"{"url":""#,
        r#"{"x":"a","x":"b"}"#,
    ] {
        println!(
            "seam_test_dup({})=={}",
            lit(s),
            encoding::has_duplicate_top_level_key(s)
        );
        let call = format!(
            "seam_encoding_str(s: {},key: {},edit dst: buf.as_mut_slice())",
            lit(s),
            lit("url")
        );
        if let Some(v) = encoding::field_str(s, "url") {
            bytes(call, v.as_bytes())
        } else {
            println!("{call}==SEAM_NONE")
        }
        println!(
            "seam_encoding_bool(s: {},key: {})=={}",
            lit(s),
            lit("ok"),
            encoding::field_bool(s, "ok")
        );
    }
    for s in [
        r#"{"kind":"spawn","program":"path:ssh"}"#,
        r#"{"kind":"execPath"}"#,
        "{}",
        r#"{"kind":"A","kind":"B"}"#,
        "bad",
    ] {
        let (k, p) = process::summary(s.as_bytes());
        for (program, v) in [(false, Some(k)), (true, p)] {
            println!(
                "seam_test_summary(s: {},program: {program},present: {},expected: {})",
                lit(s),
                v.is_some(),
                lit(v.unwrap_or_default())
            );
        }
    }
    use canvas_capture::*;
    let mut paths: Vec<(String, bool)> = serde_json::from_str(include_str!(concat!(
        env!("RUST_TREE"),
        "/data/seam/tests/fixtures/canvas-capture-paths.json"
    )))
    .unwrap();
    for n in [4096, 4097] {
        paths.push((format!("app:/tmp/{}", "a".repeat(n - 9)), n == 4096))
    }
    for (s, expected) in paths {
        assert_eq!(path_refusal(&s).is_none(), expected);
        println!(
            "seam_canvas_capture_path({})=={}",
            lit(&s),
            match path_refusal(&s) {
                None => 0,
                Some(e) if e.contains("longer") => 1,
                _ => 2,
            }
        );
    }
    for s in [
        b"\x89PNG\r\n\x1a\n\0\0".as_slice(),
        b"\xff\xd8\xff\xe0",
        b"RIFF\0\0\0\0WEBPVP8 ",
        b"\0\0\0\x18ftypheic",
        b"\0\0\0\x18ftypavif",
        b"PNG",
        b"GIF8",
        b"II*\0",
        b"BM",
    ] {
        let v = media_type_of(s)
            .map(|m| {
                [
                    "",
                    "image/png",
                    "image/jpeg",
                    "image/webp",
                    "image/gif",
                    "image/tiff",
                    "image/bmp",
                    "image/avif",
                    "image/heic",
                ]
                .iter()
                .position(|&x| x == m)
                .unwrap()
            })
            .unwrap_or(0);
        println!("seam_canvas_capture_signature({})=={v}", lit(s));
    }
    for (name, q) in [
        ("Image/JPEG", 0.5),
        ("image/jpeg", 1.5),
        ("", 0.0),
        ("z", 1.0),
    ] {
        let e = Encoding::new(name, Some(q));
        bytes(
            format!(
                "seam_canvas_capture_type(s: {},edit dst: buf.as_mut_slice())",
                lit(name)
            ),
            e.media_type.as_bytes(),
        );
        println!(
            "seam_canvas_capture_quality({q:?})=={}",
            e.quality.is_some()
        );
    }
}

pub fn network() {
    use local_network::*;
    let states = [State::Granted, State::Prompt, State::Denied, State::Unknown];
    for word in [
        "granted", "prompt", "denied", "unknown", "Unknown", "", "denied ",
    ] {
        println!(
            "seam_local_network_state_parse({})=={}",
            lit(word),
            State::parse(word).map_or(0, |v| v as u32 + 1)
        );
    }
    for origin in [
        CallOrigin::Device,
        CallOrigin::Wake,
        CallOrigin::Tool,
        CallOrigin::Action,
        CallOrigin::App,
    ] {
        bytes(
            format!(
                "seam_local_network_origin_name(id: {},edit dst: buf.as_mut_slice())",
                origin as u32 + 1
            ),
            origin.word().as_bytes(),
        );
    }
    for value in states {
        bytes(
            format!(
                "seam_local_network_state_name(id: {},edit dst: buf.as_mut_slice())",
                value as u32 + 1
            ),
            value.word().as_bytes(),
        );
    }
    launch_once(|| true);
    launch_once(|| panic!("repeat launch"));
    println!(
        "seam_test_network(op: 1,value: 0,prior: 1,ask: true,result: 0,state: {},prompts: {})",
        fact() as u32 + 1,
        prompts()
    );
    for on in [true, false] {
        launch(on);
        println!(
            "seam_test_network(op: 0,value: {},prior: 4,ask: false,result: 0,state: {},prompts: {})",
            on as u32,
            fact() as u32 + 1,
            prompts()
        );
    }
    println!(
        "seam_test_network(op: 2,value: 0,prior: 1,ask: false,result: {},state: 1,prompts: false)",
        prompts() as u32
    );
    for prior in states {
        for value in states {
            report(prior);
            let changed = report(value);
            let n = fact() as u32 + 1;
            println!(
                "seam_test_network(op: 4,value: {},prior: {},ask: false,result: {},state: {n},prompts: false)",
                value as u32 + 1,
                prior as u32 + 1,
                changed as u32
            );
            println!(
                "seam_test_network(op: 3,value: 0,prior: {n},ask: false,result: {n},state: {n},prompts: false)"
            );
            let ans = Reach {
                origin: CallOrigin::Tool,
                substitute: None,
            }
            .refusal(true);
            let tag = match ans {
                None => 0,
                Some("person-required") => 1,
                Some("local network access is denied") => 2,
                _ => unreachable!(),
            };
            println!(
                "seam_local_network_refusal(origin: 3,substitute: 0,launch: {n},risk: true)=={tag}"
            );
        }
    }
    launch(false);
}
