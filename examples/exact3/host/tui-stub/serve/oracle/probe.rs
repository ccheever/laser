fn literal(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{hex}\"")
}
fn name(kind: u32, raw: &[u8], show: bool) {
    let out = std::str::from_utf8(raw).ok().map(|s| match kind {
        0 => s.trim().to_ascii_lowercase(),
        1 => s.trim().trim_end_matches('/').to_ascii_lowercase(),
        _ => extract_authority_from_origin(s).unwrap_or_default(),
    });
    let text = out.as_deref().unwrap_or("").as_bytes();
    let n = if out.is_some() {
        text.len() as u32
    } else {
        u32::MAX
    };
    #[cfg(linked)]
    {
        let mut dst = vec![0; raw.len()];
        let got = ffi::tui_serve_name(kind, raw, &mut dst).unwrap();
        assert_eq!(got, n, "{kind} {raw:?}");
        assert_eq!(&dst[..text.len()], text, "{kind} {raw:?}");
    }
    if show {
        println!(
            "\tif not tui_serve_text(kind: {kind},raw: {},n: {n},want: {}): return false",
            literal(raw),
            literal(text)
        );
    }
}
fn main() {
    if std::env::args().nth(1).is_some() {
        let mut seed = 0x5ca11ab1u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed.rotate_left(11) as usize
        };
        let tokens = [
            "http://",
            "https://",
            "HTTP://",
            "[::1]:8080",
            "LocalHost",
            "/",
            "//",
            "\0",
            "\t",
            "雪",
            "\u{3000}",
            " ",
            "\n",
            "",
        ];
        let mut runs = 0;
        for i in 0..1_000_000 {
            let mut raw = Vec::new();
            for _ in 0..next() % 8 {
                raw.extend(tokens[next() % tokens.len()].as_bytes())
            }
            if i % 4 == 0 {
                raw.push((i >> 2) as u8)
            }
            if i % 7 == 0 {
                raw.truncate(next() % (raw.len() + 1))
            }
            for kind in 0..3 {
                name(kind, &raw, false)
            }
            runs += 1;
        }
        println!("{{\"authority\":{runs},\"host\":{runs},\"origin\":{runs}}}");
        return;
    }
    for kind in 0..3 {
        println!("pub fn test_tui_serve_text_{kind}() -> bool:");
        for s in [
            "",
            "\u{3000}",
            "http://",
            "https://",
            "http:///",
            "https://  /p",
            "http://HOST:80",
            "http://[::1]/a",
            "https://AÉz/",
            "  HoSt////\t",
            "HTTP://ABC/",
            "///",
            "a/ b",
            "http:// A\u{a0}/q",
            "https://h",
            "http://z",
        ] {
            name(kind, s.as_bytes(), true);
        }
        name(kind, b"\xff", true);
        println!("\treturn true");
    }
    println!("pub fn test_tui_serve_admission() -> bool:");
    for flags in 0..16 {
        let mut ctx = Context {
            pending_reqs: HashMap::new(),
            servers: HashMap::new(),
        };
        if flags & 1 != 0 {
            ctx.pending_reqs.insert(
                1,
                Request {
                    ws_key: (flags & 2 != 0).then_some(()),
                    pending_upgrade: (flags & 4 != 0).then_some(()),
                    server_id: 2,
                    remote_addr: String::new(),
                },
            );
        }
        if flags & 8 != 0 {
            ctx.servers.insert(
                2,
                Server {
                    budget: Arc::default(),
                    max_buffered_bytes: 16,
                },
            );
        }
        for (up, result) in [
            (true, upgrade(&ctx, 1)),
            (false, serve((), flags & 1 != 0, &[JsValue(flags & 2 != 0)])),
        ] {
            let err = result.err().unwrap_or_default();
            #[cfg(linked)]
            {
                let mut dst = [0; 96];
                let k = ffi::tui_serve_admit(up, flags, &mut dst).unwrap();
                assert_eq!(&dst[..k as usize], err.as_bytes());
            }
            println!(
                "\tif not tui_serve_request(up: {up},flags: {flags},want: {}): return false",
                literal(err.as_bytes())
            );
        }
    }
    println!("\treturn true");
    let external = Arc::new(AtomicUsize::new(2));
    let zero = BudgetGuard::try_reserve(&external, 1, 0);
    let status = u32::from(zero.is_some());
    let used = external.load(Ordering::Relaxed);
    #[cfg(linked)]
    {
        let mut state = [2, 0, 0, 0];
        assert_eq!(ffi::tui_serve_step(&mut state, 0, 0, 1).unwrap(), status);
        assert_eq!(state[0], used as u64);
    }
    println!(
        "pub fn test_tui_serve_zero_guard() -> bool:\n\tvar s: FixedArray[u64, 4]=fixed_new()\n\ts[0]=2"
    );
    println!(
        "\tif not tui_serve_queue(edit s: s.as_mut_slice(),op: 0,amount: 0,limit: 1,status: {status},used: {used},len: 0,notified: 0,held: 0): return false\n\treturn true"
    );
    for (id, limit) in [0, 1, 7, 9, 10, usize::MAX].into_iter().enumerate() {
        let budget = Arc::new(AtomicUsize::new(0));
        let mut guard = None;
        let mut slot = Some(LatestBinarySlot::new(budget.clone(), limit));
        let mut state = [0u64; 4];
        println!(
            "pub fn test_tui_serve_queue_{id}() -> bool:\n\tvar s: FixedArray[u64, 4]=fixed_new()"
        );
        for (op, amount) in [
            (3, 0),
            (2, 0),
            (2, 0),
            (3, 0),
            (2, 1),
            (2, 4),
            (2, 4),
            (0, usize::MAX),
            (1, 0),
            (0, 3),
            (2, 7),
            (2, 2),
            (2, 0),
            (3, 0),
            (1, 0),
            (0, 0),
            (1, 0),
            (2, 9),
            (3, 0),
            (2, 2),
            (4, 0),
        ] {
            let status = match op {
                0 => {
                    guard = BudgetGuard::try_reserve(&budget, limit, amount);
                    u32::from(guard.is_some())
                }
                1 => {
                    drop(guard.take());
                    1
                }
                2 => slot
                    .as_ref()
                    .unwrap()
                    .put(vec![42; amount])
                    .map_or(0, |notify| 1 + u32::from(notify)),
                3 => 1 + u32::from(slot.as_ref().unwrap().take().is_some()),
                _ => {
                    let present = slot.as_ref().unwrap().state.lock().unwrap().data.is_some();
                    drop(slot.take());
                    1 + u32::from(present)
                }
            };
            let (len, notified) = slot
                .as_ref()
                .map(|s| {
                    let v = s.state.lock().unwrap();
                    (v.data.as_ref().map_or(0, Vec::len), v.notified)
                })
                .unwrap_or_default();
            let used = budget.load(Ordering::Relaxed);
            let held = guard.as_ref().map_or(0, |g| g.bytes);
            #[cfg(linked)]
            {
                assert_eq!(
                    ffi::tui_serve_step(&mut state, op, amount as u64, limit as u64).unwrap(),
                    status
                );
                assert_eq!(
                    state,
                    [used as u64, len as u64, notified as u64, held as u64]
                );
            }
            println!(
                "\tif not tui_serve_queue(edit s: s.as_mut_slice(),op: {op},amount: {amount},limit: {limit},status: {status},used: {used},len: {len},notified: {},held: {held}): return false",
                notified as u64
            );
        }
        println!("\treturn true");
    }
}
