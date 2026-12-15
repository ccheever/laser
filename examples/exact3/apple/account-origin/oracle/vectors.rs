use exact_apple_account_origin::wait_ns;
use std::time::{Duration, Instant};

fn main() {
    #[cfg(target_vendor = "apple")]
    apple();
    headers();
    lifecycle();
    startup();
    view();
    retirement();
    records();
    let epoch = Instant::now();
    let mut seed = 417u64;
    // tests/lifecycle.rs idle_law, a_request_in_flight_with_no_deadline...
    for delta in [0, 1, 5_000_000, u32::MAX as u64, 1 << 42]
        .into_iter()
        .chain((0..8).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed >> 10
        }))
    {
        for (at, now) in [(0, delta), (delta, 0), (delta + 1, 1)] {
            for (s, p) in [(false, false), (true, true), (false, true), (true, false)] {
                let answer = wait_ns(
                    s,
                    p.then_some(epoch + Duration::from_nanos(at)),
                    epoch + Duration::from_nanos(now),
                );
                let duration = Duration::from_nanos(at.saturating_sub(now));
                println!("pub fn test_ao_wait_{delta}_{at}_{now}_{s}_{p}() -> bool:\n\tif ao_delay(settled: {s},present: {p},future: {},seconds: {},nanos: {})!={answer}: return false\n\treturn ao_wait(settled: {s},present: {p},at: {at},now: {now})=={answer}",p && at>=now,duration.as_secs(),duration.subsec_nanos());
            }
            if delta == 0 {
                break;
            }
        }
    }
}

fn literal(bytes: &[u8]) -> String {
    let body: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{body}\"")
}

fn headers() {
    use exact_apple_account_origin::{decode_headers, encode_headers};
    let mut inputs = vec![
        vec![],
        vec![255; 4],
        b"X-Note: one\nInjected: two\n".to_vec(),
    ];
    for (id, fields) in [
        vec![
            ("X-Note", "one\nInjected: two"),
            ("Authorization", "Bearer t"),
            ("Empty", ""),
        ],
        vec![("A", "b")],
        vec![("Location", "https://elsewhere.example/")],
        vec![("", ""), ("🍎", "é\0")],
    ]
    .into_iter()
    .enumerate()
    {
        let pairs: Vec<_> = fields
            .iter()
            .map(|&(n, v)| (n.to_string(), v.to_string()))
            .collect();
        let bytes = encode_headers(&pairs);
        println!(
            "pub fn test_ao_encode_{id}() -> bool:\n\tvar dst: FixedArray[u8,{}]=fixed_new()",
            bytes.len()
        );
        let mut p = 0;
        for field in fields.iter().flat_map(|&(a, b)| [a, b]) {
            println!("\tif ao_encode(s: {},edit dst: dst.as_mut_slice().tail_mut({p}))!={}: return false",literal(field.as_bytes()),4+field.len());
            p += field.len() + 4;
        }
        println!("\treturn dst.as_slice().eq_at(0,{})", literal(&bytes));
        if id == 1 {
            for i in 1..bytes.len() {
                inputs.push(bytes[..i].to_vec());
            }
            let mut bad = bytes.clone();
            bad[4] = 255;
            inputs.push(bad);
            let mut bad = bytes.clone();
            bad[9] = 255;
            inputs.push(bad);
        }
        inputs.push(bytes);
    }
    for (id, bytes) in inputs.iter().enumerate() {
        let expected = decode_headers(bytes);
        println!("pub fn test_ao_decode_{id}() -> bool:\n\tvar spans: FixedArray[u64,16]=fixed_new()\n\tlet n=ao_decode(s: {},edit spans: spans.as_mut_slice())",literal(bytes));
        if let Some(fields) = expected {
            let mut start = 4;
            for (i, text) in fields.iter().flat_map(|(a, b)| [a, b]).enumerate() {
                let end = start + text.len();
                println!("\tif spans[{i}]!={}: return false", start + (end << 32));
                start = end + 4;
            }
            println!("\treturn n=={}", fields.len() * 2);
        } else {
            println!("\treturn n== -1");
        }
    }
}

fn records() {
    use exact_apple_account_origin::{read_record, write_record, RECORD};
    let mut config = fixture::config();
    let good = write_record(&config, &[]);
    let mut cases = vec![
        good.clone(),
        format!("{good}\nnotes.key\nother.key\nnotes.key"),
        good.replace("openid profile", "openid openid"),
        good.replace("openid profile", "openid custom"),
        good.replace("openid profile", "a\u{a0}b"),
        good.replace("openid profile", "a\u{a0}b")
            .replace("auth.access_token", ".bad"),
        good.replace("auth.access_token", ".bad"),
        good.replace("openid profile", "a b c d e f g h i j"),
        format!("{good}\na\nb\nc\nd\ne\nf\ng\nh\ni"),
        good.replace("/authorize", "/authorize?aa=1&bb=2"),
        good.replace("/authorize", "/authorize?aa=1&aa=2"),
        good.replace("https://id.example/token", "ftp://id.example/token"),
        good.replace('\n', "\r\n"),
        format!("{good}\0"),
        format!("{good}\n"),
        format!("{good}\n../invalid grant"),
        format!("{good}\nnotes.key\nnotes.key\nauth.access_token"),
        good.replace("openid profile", "  openid  profile  "),
        format!("{good}\n.x"),
        format!("{good}\nx"),
        format!("{good}\nx.y"),
        format!("{good}\n{}", "x".repeat(64)),
        format!("{good}\n{}", "x".repeat(65)),
        good.replace("id.example", "bücher.example"),
        good.replace("id.example", "xn--bcher-kva.example"),
    ];
    for i in 0..7 {
        let mut parts: Vec<_> = good.split('\n').collect();
        cases.push(parts[..i].join("\n"));
        parts[i] = "";
        cases.push(parts.join("\n"));
        parts[i] = "a\u{85}";
        cases.push(parts.join("\n"));
    }
    for (i, grants) in [
        vec!["notes.key".into()],
        vec![],
        vec!["a".into(), "b".into()],
    ]
    .into_iter()
    .enumerate()
    {
        let record = write_record(&config, &grants);
        cases.push(record.clone());
        let mut body = String::new();
        let mut ends = vec![];
        for part in [
            &config.issuer,
            &config.authorization_endpoint,
            &config.token_endpoint,
            &config.client_id,
            &config.callback_uri,
            &config.access_secret,
        ]
        .into_iter()
        .chain(&config.scopes)
        .chain(&grants)
        {
            body.push_str(part);
            ends.push(body.len());
        }
        println!("pub fn test_ao_write_{i}() -> bool:\n\tvar dst: FixedArray[u8,{}]=fixed_new()\n\tvar ends: FixedArray[u32,{}]=fixed_new()",record.len(),ends.len());
        for (j, end) in ends.iter().enumerate() {
            println!("\tends[{j}]={end}");
        }
        println!("\tif ao_write(data: {},ends: ends.as_slice(),scopes: {},edit dst: dst.as_mut_slice())!={}: return false\n\treturn dst.as_slice().eq_at(0,{})",literal(body.as_bytes()),config.scopes.len(),record.len(),literal(record.as_bytes()));
        config.scopes.clear();
    }
    config.client_id = "legit\ncom.hijack.example:/cb\nevil.secret\nopenid\nevil.grant".into();
    config.scopes = vec!["openid".into(), "profile".into()];
    cases.push(write_record(&config, &[]));
    for (i, input) in cases.iter().enumerate() {
        let result = read_record(input);
        println!("pub fn test_ao_record_{i}() -> bool:\n\tlet s={}\n\tvar fields: FixedArray[u64,32]=fixed_new()\n\tlet n=ao_record(s:,edit fields: fields.as_mut_slice())",literal(input.as_bytes()));
        if let Err(err) = &result {
            let bad = err
                .split_once("invalid grant `")
                .map(|(_, v)| {
                    v.strip_suffix("`; rebuild the app from its manifest")
                        .unwrap()
                })
                .unwrap_or("");
            let code: String = if err.starts_with("invalid_config.") {
                "as_i64(ao_check_config(s:,fields: fields.as_slice().take(as_u32(n))))".into()
            } else if err.contains("empty grant") {
                "-11".into()
            } else if !bad.is_empty() {
                "-12".into()
            } else {
                "n".into()
            };
            println!("\tvar dst: FixedArray[u8,{}]=fixed_new()\n\tif ao_explain(code: {code},bad: {},edit dst: dst.as_mut_slice())!={}: return false\n\tif not dst.as_slice().eq_at(0,{}): return false",err.len(),literal(bad.as_bytes()),err.len(),literal(err.as_bytes()));
            if err.contains("forbidden") {
                println!("\treturn n== -8");
                continue;
            }
            if let Some(idx) = RECORD
                .iter()
                .position(|k| err.contains(&format!("has no `{k}`")))
            {
                println!("\treturn n== -{}", idx + 1);
                continue;
            }
        }
        println!("\tif n<7: return false\n\tlet tag=ao_check_config(s:,fields: fields.as_slice().take(as_u32(n)))");
        match result {
            Ok((cfg, grants)) => {
                println!("\tif tag!=0 or n!={}: return false", 7 + cfg.scopes.len());
                for (j, v) in [
                    &cfg.issuer,
                    &cfg.authorization_endpoint,
                    &cfg.token_endpoint,
                    &cfg.client_id,
                    &cfg.callback_uri,
                    &cfg.access_secret,
                ]
                .into_iter()
                .chain(&cfg.scopes)
                .enumerate()
                {
                    println!(
                        "\tif not ao_same(s:,span: fields[{}],expected: {}): return false",
                        if j < 6 { j } else { j + 1 },
                        literal(v.as_bytes())
                    );
                }
                println!("\tvar g: FixedArray[u64,16]=fixed_new()\n\tif ao_grants(s:,secret: fields[5],scopes: fields[6],edit grants: g.as_mut_slice())!={}: return false",grants.len());
                for (j, v) in grants.iter().enumerate() {
                    println!(
                        "\tif not ao_same(s:,span: g[{j}],expected: {}): return false",
                        literal(v.as_bytes())
                    );
                }
                println!("\treturn true");
            }
            Err(err) if err.starts_with("invalid_config. ") => {
                println!("\tvar msg: FixedArray[u8,128]=fixed_new()\n\tlet size=oa_help(tag:,edit dst: msg.as_mut_slice())\n\treturn gr_eq(a: msg.as_slice().take(size),b: {})",literal(err["invalid_config. ".len()..].as_bytes()));
            }
            Err(err) => {
                let code = if err.contains("empty grant") {
                    -11
                } else {
                    assert!(err.contains("invalid grant"));
                    -12
                };
                println!("\tvar g: FixedArray[u64,16]=fixed_new()\n\treturn tag==0 and ao_grants(s:,secret: fields[5],scopes: fields[6],edit grants: g.as_mut_slice())== {code}");
            }
        }
    }
}
mod fixture {
    include!("fixture.rs.inc");
}

#[path = "../tests/support/mod.rs"]
mod support;

fn lifecycle() {
    use exact_apple_account_origin::Startup;
    for (id, mode) in [Startup::Active, Startup::Prewarming]
        .into_iter()
        .enumerate()
    {
        let world = support::World::local();
        let mut host = world.launch(mode);
        host.settle();
        let first = host.origin.mount();
        let active = host.origin.active();
        host.origin.activate();
        host.settle();
        let gen = host.origin.generation();
        let mount = host.origin.mount();
        let debt = host.origin.outstanding();
        let settled = host.origin.settled();
        let live = host.origin.engine_for(mount).is_ok();
        let gone = host.origin.engine_for(0).is_ok();
        assert_eq!(host.origin.phase(), Some(exact_auth_door::Phase::Outside));
        println!("pub fn test_ao_activation_{id}() -> bool:
\tvar f: FixedArray[u64,12]=fixed_new()
\tao_start(edit frame: f.as_mut_slice(),active: {})
\tlet action=ao_install(edit frame: f.as_mut_slice())
\tif (action==2)!={active}: return false
\tif action==2:
\t\tif not ao_open(edit frame: f.as_mut_slice()): return false
\t\tif ao_follow(edit frame: f.as_mut_slice(),generation: {gen},phase: 1,read: true)!=3: return false
\tif f[6]!={first}: return false
\tao_start(edit frame: f.as_mut_slice(),active: true)
\tif ao_open(edit frame: f.as_mut_slice()):
\t\tif ao_follow(edit frame: f.as_mut_slice(),generation: {gen},phase: 1,read: true)!=3: return false
\tif f[6]!={mount} or ao_engine(mount: {mount},current: f[6])!={live}: return false
\tif ao_engine(mount: 0,current: f[6])!={gone}: return false
\treturn ao_settled(door: true,starting: false,unlocking: false,debt: {debt})=={settled}",mode==Startup::Active);
    }
}

fn startup() {
    use exact_apple_account_origin::{Answers, Trying};
    use exact_secrets::{CredentialLease, LeasedBackend, SecretError};
    let world = support::World::local();
    for (i, (refused, cached)) in [(true, true), (false, true), (false, false)]
        .into_iter()
        .enumerate()
    {
        let store = Trying::new(world.backend());
        let mut answers = Answers::default();
        if refused {
            answers.refused = Some(SecretError::Busy);
        }
        if cached {
            answers.reads.insert("example".to_owned(), Ok(None));
        }
        store.prime(answers);
        let (lease, read) = store.trying(|| match store.try_lease() {
            Err(SecretError::Busy) => (4, None),
            Ok(lease) => (
                3,
                Some(match lease.read_credential("example") {
                    Ok(None) => 1,
                    Err(SecretError::Busy) => 3,
                    other => panic!("{other:?}"),
                }),
            ),
            _ => panic!("unexpected lease failure"),
        });
        println!("pub fn test_ao_startup_{i}() -> bool:\n\tif ao_lease(mode: 1,primed: true,refused: {refused},blocking: false)!={lease}: return false");
        if let Some(code) = read {
            println!("\tif ao_read(mode: 1,cached: {cached},held: false)!={code}: return false");
        }
        println!("\treturn true");
    }
}

fn view() {
    use exact_apple_account_origin::{
        exact_account_view_error, exact_account_view_free, exact_account_view_open,
        exact_account_view_resize, AccountOrigin, Startup,
    };
    use exact_engine_api::{Engine, Verdict, Viewport};
    let world = support::World::local();
    for (i, raw) in [
        b"\xff".as_slice(),
        b"x\xe2\x80",
        b"x\xe2\x80!",
        b"abcdefghij\xf0\x90\x80a",
    ]
    .into_iter()
    .enumerate()
    {
        let mut shown = world.launch(Startup::Active);
        shown.settle();
        unsafe {
            let v = AccountOrigin::view((&mut shown.origin).into());
            assert!(!exact_account_view_open(v, raw.as_ptr(), raw.len()));
            let mut n = 0;
            let ptr = exact_account_view_error(v, &mut n);
            let msg = std::slice::from_raw_parts(ptr, n);
            println!("pub fn test_ao_view_text_{i}() -> bool:\n\tvar buf: FixedArray[u8,{n}]=fixed_new()\n\tif ao_view_text(s: {},offset: 0,edit msg: buf.as_mut_slice())!={n}: return false\n\treturn buf.as_slice().eq_at(0,{})",literal(raw),literal(msg));
            exact_account_view_error(v, &mut n);
            assert_eq!(n, 0);
            exact_account_view_free(v);
        }
    }
    for (i, width) in [390.0, 0.0, -1.0, 400.0].into_iter().enumerate() {
        let mut direct = world.launch(Startup::Active);
        let mut shown = world.launch(Startup::Active);
        direct.settle();
        shown.settle();
        let viewport = Viewport {
            width,
            height: 844.0,
            font: 17.0,
        };
        let code = match direct.engine().resize(viewport) {
            Verdict::Accepted => 0,
            Verdict::Queued => 1,
            Verdict::Idle => 2,
            Verdict::Dropped => 3,
            _ => 4,
        };
        // The view borrows the second origin until this call returns.
        let ok = unsafe {
            let v = AccountOrigin::view((&mut shown.origin).into());
            let result = exact_account_view_resize(v, width, 844.0, 17.0);
            exact_account_view_free(v);
            result
        };
        println!("pub fn test_ao_view_{i}() -> bool:\n\treturn ao_verdict(route: 0,verdict: {code})=={ok}");
    }
}

fn retirement() {
    use exact_apple_account_origin::Startup;
    use std::sync::atomic::Ordering::SeqCst;
    let world = support::World::new();
    let mut host = world.launch(Startup::Active);
    host.carrier.hold.store(true, SeqCst);
    host.sign_in("acct-a");
    let held = host.carrier.held_ids();
    let generation = host.origin.generation();
    let start = host.origin.cancelled();
    let stale = host.origin.stale();
    host.press("sign-out");
    let end = host.origin.generation();
    let cancels = host.carrier.cancels();
    let count = host.origin.cancelled() - start;
    let stale = host.origin.stale() - stale;
    assert_eq!(held, cancels);
    assert_eq!(held.len(), 1);
    let id = held[0];
    println!("pub fn test_ao_activation_retirement() -> bool:
\tvar f: FixedArray[u64,12]=fixed_new()
\tvar rows: FixedArray[u64,2]=fixed_new()
\tf[7]={}
\tif ao_issue(edit frame: f.as_mut_slice(),edit rows: rows.as_mut_slice(),generation: {generation})!={id}: return false
\tif not ao_cancel(reason: 3,gen: rows[1],current: {end},ticket: false,attempt: false,same: false): return false
\tif ao_retire(edit frame: f.as_mut_slice(),edit rows: rows.as_mut_slice(),id: {},cancel: true)!=0: return false
\tif ao_retire(edit frame: f.as_mut_slice(),edit rows: rows.as_mut_slice(),id: {id},cancel: false)!= -1: return false
\tao_verdict_stale(edit frame: f.as_mut_slice(),stale: true)
\treturn f[9]=={count} and f[8]=={stale} and f[11]==0",id-1,cancels[0]);
}

#[cfg(target_vendor = "apple")]
fn apple() {
    use exact_apple_account_origin::{encode_headers, Answer, SendDone, SheetDone};
    use exact_engine_api::FailureKind;
    use std::ffi::c_void;
    unsafe extern "C" {
        fn exact_account_origin_authorized(
            done: *mut c_void,
            end: i32,
            text: *const u8,
            len: usize,
        );
        fn exact_account_origin_answered(
            done: *mut c_void,
            status: i32,
            headers: *const u8,
            n: usize,
            body: *const u8,
            len: usize,
        );
    }
    for (i, raw) in [
        b"".as_slice(),
        b"ok",
        b"\xf0\x9f\x90\xa6",
        b"\xe2\x80",
        b"\xe2\x80!",
        b"\xffx\xfe",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
    ]
    .into_iter()
    .enumerate()
    {
        let (tx, rx) = std::sync::mpsc::channel();
        let done: SheetDone = Box::new(move |_, s| tx.send(s).unwrap());
        unsafe {
            exact_account_origin_authorized(
                Box::into_raw(Box::new(done)).cast(),
                0,
                raw.as_ptr(),
                raw.len(),
            );
        }
        let expected = rx.recv().unwrap();
        println!("pub fn test_ao_lossy_{i}() -> bool:\n\tvar buf: FixedArray[u8,{}]=fixed_new()\n\tif ao_lossy(s: {},edit dst: buf.as_mut_slice())!={}: return false\n\treturn buf.as_slice().eq_at(0,{})",expected.len().max(1),literal(raw),expected.len(),literal(expected.as_bytes()));
    }
    for (i, end) in [-1, 0, 1, 2, 3].into_iter().enumerate() {
        let (tx, rx) = std::sync::mpsc::channel();
        let done: SheetDone = Box::new(move |tag, _| tx.send(tag as u32).unwrap());
        // The C API consumes the box once, before the input is released.
        unsafe {
            exact_account_origin_authorized(
                Box::into_raw(Box::new(done)).cast(),
                end,
                b"x".as_ptr(),
                1,
            );
        }
        println!(
            "pub fn test_ao_sheet_{i}() -> bool:\n\treturn ao_sheet({end})=={}",
            rx.recv().unwrap()
        );
    }
    for (i, status) in [-4, -3, -2, -1, 0, 200, 307, 65535, 65536]
        .into_iter()
        .enumerate()
    {
        let mut h = encode_headers(&[("Location".into(), "https://elsewhere.example/".into())]);
        for valid in [true, false] {
            if !valid {
                h.pop();
            }
            let (tx, rx) = std::sync::mpsc::channel();
            let done: SendDone = Box::new(move |value| tx.send(value).unwrap());
            // Same ownership and header fixture as ffi_tests.rs.
            unsafe {
                exact_account_origin_answered(
                    Box::into_raw(Box::new(done)).cast(),
                    status,
                    h.as_ptr(),
                    h.len(),
                    b"x".as_ptr(),
                    1,
                );
            }
            let code = match rx.recv().unwrap() {
                Answer::Response {
                    status: s,
                    headers,
                    body,
                } => {
                    assert_eq!(i32::from(s), status);
                    assert_eq!(encode_headers(&headers), h);
                    assert_eq!(body, b"x");
                    0
                }
                Answer::Failed {
                    kind: FailureKind::Timeout,
                    ..
                } => 2,
                Answer::Failed {
                    kind: FailureKind::Network,
                    ..
                } => 4,
                Answer::Failed {
                    kind: FailureKind::Refused,
                    message,
                } if message == "x" => 3,
                Answer::Failed {
                    kind: FailureKind::Refused,
                    message,
                } if message.contains("headers do not decode") => 1,
                other => panic!("{other:?}"),
            };
            println!("pub fn test_ao_response_{i}_{valid}() -> bool:\n\treturn ao_response(status: {status},valid: {valid})=={code}");
        }
    }
}
