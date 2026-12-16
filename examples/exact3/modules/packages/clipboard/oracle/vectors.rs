mod host;
use exact_pkg_clipboard::*;
use serde_json::{json, Value};

fn main() {
    let fixtures: Value = serde_json::from_str(include_str!("../vectors/sanitize.json")).unwrap();
    images(&fixtures);
    markup(&fixtures);
    writers();
    reducer(&fixtures);
    tracker(&[
        (1, 100, "a"),
        (1, 500, "b"),
        (3, 200, ""),
        (4, 0, ""),
        (1, 8, "c"),
        (1, 10, "a"),
        (1, 7, "a"),
        (1, 9, "b"),
        (2, 0, "c"),
        (2, 0, "c"),
        (3, 6, ""),
        (3, 7, ""),
        (4, 0, ""),
        (4, 0, ""),
    ]);
    // Removing the root transfers both expiry words from its successor.
    let rollover = 1u64 << 32;
    for (root, successor) in [(1, rollover), (rollover, rollover - 1), (1, u64::MAX)] {
        tracker(&[
            (1, root, "m"),
            (1, 2, "a"),
            (1, successor, "z"),
            (2, 0, "m"),
            (3, 5, ""),
            (3, successor - 1, ""),
            (3, successor, ""),
        ]);
    }
    for input in [
        vec!["a/b", "a\0\x05b"],
        vec!["a/b", "a\0\x01"],
        vec![
            "b", "a\0", "a//b", "a", "a/b", "", ".", "a/./b", "../x", "/x", "a\0\x05b",
        ],
        vec![
            "aa", "a", "a/aa", "a\0", "a/b", "a\0\x01", "a\0\x05b", "a//b", "a\0\0",
        ],
    ] {
        let mut t = ClipboardTempTracker::default();
        let mut states = Vec::new();
        for (i, key) in input.iter().enumerate() {
            t.track((*key).into(), (i as u64 + 1) * 100);
            states.push(t.paths());
        }
        println!("{}", json!(["path", input, states]));
    }
    for kind in [b"abc1", b"a1cd", b"IE\0D", b"abcZ", b"abcz"] {
        let mut img = b"\x89PNG\r\n\x1a\n".to_vec();
        img.extend(chunk(b"IHDR", &[0; 13]));
        img.extend(chunk(kind, &[]));
        img.extend(chunk(b"IEND", &[]));
        png(&img);
    }
    host::run();
    for marker in ["one", "two", "three", "x", "p", "r", "A", "B"] {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend(chunk(b"IHDR", &[0; 13]));
        bytes.extend(chunk(b"eXIf", b"PRIVATE"));
        bytes.extend(chunk(b"IDAT", marker.as_bytes()));
        bytes.extend(chunk(b"IEND", b""));
        if marker == "three" {
            bytes.drain(8..33);
        }
        png(&bytes);
    }
    png(b"bad");
    println!("{}", json!(["identity", PACKAGE_ID, "writeText"]));
    println!("{}", json!(["limit", MAX_CLIPBOARD_BYTES]));
    println!(
        "{}",
        json!(["schema", serde_json::to_string(&schema()).unwrap()])
    );
    let mut inputs = vec![vec![], b"123456789".to_vec(), (0..=255).collect()];
    for p in fixtures["png"].as_array().unwrap() {
        for c in p["chunks"].as_array().unwrap() {
            let mut v = c[0].as_str().unwrap().as_bytes().to_vec();
            let hex = c[1].as_str().unwrap();
            v.extend(
                (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()),
            );
            inputs.push(v);
        }
    }
    let mut seed = 817u32;
    for n in [
        1, 4, 7, 31, 128, 63, 64, 65, 66, 127, 129, 255, 257, 1024, 4097,
    ] {
        inputs.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect(),
        );
    }
    inputs.sort();
    inputs.dedup();
    for v in inputs {
        println!("{}", json!(["crc", v, crc32_ieee(&v)]));
    }
}
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
    let mut v = (data.len() as u32).to_be_bytes().to_vec();
    v.extend(kind);
    v.extend(data);
    v.extend(crc32_ieee(&v[4..]).to_be_bytes());
    v
}
fn png(v: &[u8]) {
    use SanitizeError::*;
    let mut detail = 0;
    let mut status = 0;
    let answer = sanitize_png(v).unwrap_or_else(|e| {
        status = ffi::ExactClipboardStatus::of(&e) as i32;
        if let InvalidChunkType { chunk_type }
        | BadChunkCrc { chunk_type }
        | UnknownCriticalChunk { chunk_type } = e
        {
            detail = u32::from_le_bytes(chunk_type)
        }
        vec![]
    });
    println!("{}", json!(["png", v, status, detail, answer]));
}
fn images(fixtures: &Value) {
    let sig = b"\x89PNG\r\n\x1a\n";
    // A complete header and four trailing bytes. Exactly zero data bytes fit.
    for declared in [0u32, 1, 2] {
        let mut image = sig.to_vec();
        image.extend(declared.to_be_bytes());
        image.extend(b"IHDR\0\0\0\0");
        png(&image);
    }
    let mut exact = sig.to_vec();
    exact.extend(chunk(b"IHDR", &[0; 13]));
    exact.extend(chunk(b"IEND", &[1]));
    png(&exact);
    png(&exact[..exact.len() - 1]);
    for p in fixtures["png"].as_array().unwrap() {
        let mut v = p["signature"].as_str().map_or(sig.to_vec(), hex);
        for c in p["chunks"].as_array().unwrap() {
            v.extend(chunk(
                c[0].as_str().unwrap().as_bytes(),
                &hex(c[1].as_str().unwrap()),
            ));
            if c[2] == "bad-crc" {
                *v.last_mut().unwrap() ^= 1
            }
        }
        v.extend(hex(p["trailing"].as_str().unwrap_or("")));
        v.truncate(v.len() - p["truncate"].as_u64().unwrap_or(0) as usize);
        png(&v);
    }
    png(&[sig.as_slice(), b"\xff\xff\xff\xffIHDR\0\0\0\0"].concat());
    for i in 0..sig.len() {
        let mut wrong = *sig;
        wrong[i] ^= 1;
        png(&wrong);
    }
    let mut image = sig.to_vec();
    for name in ALLOWED_PNG_CHUNKS.iter().filter(|&&n| n != *b"IEND") {
        image.extend(chunk(name, b""))
    }
    for name in [b"zzzz", b"azAZ", b"IEND"] {
        image.extend(chunk(name, b""))
    }
    png(&image);
    for n in 0..=22 {
        png(&image[..n]);
    }
    for x in b"@AZ[\x60az{" {
        let mut i = image[..20].to_vec();
        i.extend(chunk(&[*x, b'a', b'z', b'Z'], b""));
        png(&i)
    }
}
fn markup(fixtures: &Value) {
    use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
    use exact_module_schema::Target;
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let html = |text: &str| {
        let clean = sanitize_html(text).unwrap();
        let (state, _) = ClipboardReducer.step(
            &ClipboardReducer.initial_state(),
            &ReducerInput::Call {
                request_id: 1,
                operation: "writeHtml".into(),
                args: [("html".into(), json!(text))].into(),
            },
            &env,
        );
        println!("{}", json!(["html", text, clean, state.session["text"]]));
    };
    html("&#x10FFFF0;|&#11141110;|&#x10fffe0;|&#X10FFFF;");
    html("&#x10ffff;|&#1114111;|&#x110000;|&#1114112;|&#11141119;");
    for v in fixtures["html"].as_array().unwrap() {
        html(v["input"].as_str().unwrap());
    }
    for s in ["", "<", "</", "a<?xml?>b<!-- ok -->c", "a<a HreF = ' HTTP://a b '/>t", "<a href href=https://abc>hi", "<a href=mailto:>a</a>", "<a href=HTTP://>a", "<a href='\u{7f}https://\tq\n\u{1f} '>", "<b>\0&#0;&#1114111;&#x110000;&#xD800;&#xDFFF;&#xD7FF;&#57344;&#X1F951; &amp;&gt;&lt;&quot;&apos;&#99999999999999;&#X;&#;</b>", "<p>a<br><hr>b</p><p>c</p>", "<title>xxx</titler>a</TITLE />b", "<noscript></noscript", "<a href='oops", "<a href=", "<b>_</b> <p>x\n</p><div>y", "<b>Fish &amp; chips</b>","<p onclick=\"x()\">Safe<script>evil()</script></p>","<b onclick=x>b</b>","<b>old</b>", "<img src=x onerror=alert(1)>","<p onclick=\"x()\">p</p>","<a href=\"java&#x73;cript:x\">x</a>","<a href='javascript:alert(1)'>x</a>"]{html(s)}
    for entity in [
        "&apos;", "&amp;", "&lt;", "&gt;", "&quot;", "&apos", "&amp", "&lt", "&gt", "&quot",
    ] {
        html(entity)
    }
    html("<p>a</p>between<b>bold</b>tail");
    for depth in [MAX_DEPTH - 1, MAX_DEPTH, MAX_DEPTH + 1, MAX_DEPTH + 10] {
        html(&("<b>".repeat(depth) + "x"));
    }
    for raw in [
        "x<P>y</P>z",
        "x<span>y</span>z",
        "x<DIV>y</DIV>z",
        "<a href='https:/'>x",
        "<a href='https://'>y",
        "<a href='http:/'>x",
        "<a href='mailto'>x",
        "<a href='hTtP://'>x",
        "&#x0;&#1;&#x10ffff;&#x110000;",
        "<script></SCRIPT><p>b</p>",
    ] {
        html(raw);
    }
    for tag in ALLOWED_TAGS.iter().chain(DROP_BODY_TAGS) {
        html(&format!("before<{}>body</{tag}>after", tag.to_uppercase()));
    }
    let mut seed = 731u32;
    let parts = [
        "<", ">", "/", "'", "=", "\r", "\u{c}", "&#", "a", "x", "<h1>", "<a href=", "<b>", "</b>",
        "</a>", "&amp;", "😀",
    ];
    for _ in 0..24 {
        let mut s = String::new();
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(parts[(seed as usize) % parts.len()]);
        }
        html(&s);
    }
    for bad in [
        &[255, 254][..],
        &[0xc0, 0x80],
        &[0xed, 0xa0, 0x80],
        &[240, 144, 128],
    ] {
        println!(
            "{}",
            json!([
                "invalid",
                bad,
                ffi::sanitize_html_bytes(bad).unwrap_err() as i32
            ])
        );
    }
}
fn writers() {
    use exact_module_schema::Target;
    for target in Target::ALL {
        for grant in [false, true] {
            let mut w = writer::ClipboardWriter::open(1, 2, target, grant);
            let mut results = vec![];
            if let Some(w) = &mut w {
                let text = "diary 🥑";
                results.push(w.begin(text, false).unwrap_or(0));
                let id = w.begin(text, true).unwrap_or(0);
                results.push(id);
                results.push(w.finish(id + 1, true) as u64);
                results.push(w.begin(text, true).unwrap_or(0));
                results.push(w.finish(id, true) as u64);
                results.push(w.finish(id, true) as u64);
                let id = w.begin("", true).unwrap_or(0);
                results.push(id);
                results.push(w.finish(id, false) as u64);
            }
            println!(
                "{}",
                json!(["writer", target.as_str(), grant, w.is_some(), results])
            );
        }
    }
    for i in (0..=11).chain([99, -1]) {
        let code = unsafe { std::ffi::CStr::from_ptr(ffi::exact_clipboard_status_code(i)) }
            .to_str()
            .unwrap();
        println!("{}", json!(["code", i as u32, code]));
    }
    for (out, input, len) in [
        (false, true, 1),
        (true, false, 4),
        (true, false, 0),
        (true, true, 1),
    ] {
        let mut buf = ffi::ExactClipboardBuffer {
            ptr: std::ptr::null_mut(),
            len: 42,
        };
        let status = unsafe {
            ffi::exact_clipboard_sanitize_html(
                if input {
                    b"test".as_ptr()
                } else {
                    std::ptr::null()
                },
                len,
                if out { &mut buf } else { std::ptr::null_mut() },
            )
        };
        println!(
            "{}",
            json!([
                "buffer",
                out,
                input,
                len,
                status,
                buf.len,
                buf.ptr.is_null()
            ])
        );
        unsafe {
            ffi::exact_clipboard_buffer_free(&mut buf);
            ffi::exact_clipboard_buffer_free(&mut buf);
        }
    }
}
fn reducer(fixtures: &Value) {
    use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, StepEnv};
    use exact_module_schema::Target;
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let mut state = ClipboardReducer.initial_state();
    println!(
        "{}",
        json!(["initial", serde_json::to_string(&state).unwrap()])
    );
    let mut id = 0;
    let mut send = |name: &str, key: &str, arg: Value| {
        id += 1;
        let (next, effects) = ClipboardReducer.step(
            &state,
            &ReducerInput::Call {
                request_id: id,
                operation: name.into(),
                args: [(key.into(), arg.clone())].into(),
            },
            &env,
        );
        let tag = match effects.as_slice() {
            [] => 0,
            [ReducerEffect::Reply { request_id, result }] => {
                assert_eq!(*request_id, id);
                match result {
                    Err(e) if e == "INVALID_PNG" => 6,
                    Err(_) => 5,
                    Ok(Value::Object(_)) => 1,
                    Ok(Value::String(_)) => 3,
                    Ok(_) if next.session["text"].is_null() => 4,
                    Ok(_) => 2,
                }
            }
            _ => unreachable!(),
        };
        let vals = arg.as_array().map(|a| {
            a.iter()
                .map(|n| n.as_u64().unwrap_or(u64::MAX))
                .collect::<Vec<_>>()
        });
        println!(
            "{}",
            json!([
                "reduce",
                name,
                arg.as_str().unwrap_or_default(),
                vals,
                tag,
                next.session["html"],
                next.session["text"]
            ])
        );
        state = next;
    };
    send("readText", "", Value::Null);
    send("writeText", "text", json!("first"));
    send("readText", "", Value::Null);
    send("writeHtml", "html", json!("<b>Fish &amp; chips</b>"));
    send("readText", "", Value::Null);
    send("writeHtml", "html", json!("&<br>🤍"));
    for n in [
        json!([0]),
        json!([255]),
        json!([256]),
        json!([1, -1]),
        json!([null]),
        Value::Null,
    ] {
        send("writePng", "png", n)
    }
    let mut image = b"\x89PNG\r\n\x1a\n".to_vec();
    for c in fixtures["png"][0]["chunks"].as_array().unwrap() {
        image.extend(chunk(
            c[0].as_str().unwrap().as_bytes(),
            &hex(c[1].as_str().unwrap()),
        ));
    }
    send("writePng", "png", json!(image));
    send("readText", "", Value::Null);
    send("writeText", "text", Value::Null);
    send("unknown", "", Value::Null);
}
fn tracker(operations: &[(u32, u64, &str)]) {
    let mut tr = ClipboardTempTracker::default();
    let dir = std::env::temp_dir().join(format!("clip-oracle-{}", std::process::id()));
    let paths = |t: &ClipboardTempTracker| {
        t.paths()
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let mut events = vec![];
    for &(op, time, key) in operations {
        let before = paths(&tr);
        match op {
            1 => tr.track(dir.join(key), time),
            2 => {
                tr.discard(&dir.join(key));
            }
            3 => {
                tr.sweep_expired(time);
            }
            _ => {
                tr.destroy();
            }
        }
        let after = paths(&tr);
        let removed: Vec<_> = before.iter().filter(|p| !after.contains(p)).collect();
        events.push(json!([op, time, key, before, after, removed]));
    }
    println!("{}", json!(["tracker", events]));
}
