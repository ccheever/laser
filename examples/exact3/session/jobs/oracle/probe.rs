use std::{
    hint::black_box,
    path::{Component, Path},
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};
#[path = "jobs.rs"]
mod k;
static SKIP: AtomicUsize = AtomicUsize::new(0);

fn exercise() {
    let (mut rows, mut data, mut waits, mut event) = ([0; 8], [0; 64], [0; 6], [0; 2]);
    assert!(k::ses_handle_valid(b"ios").unwrap());
    assert_eq!(k::ses_handle_key(&rows, b"s", false, &mut data).unwrap(), 8);
    assert_eq!(
        k::ses_handle_start(&mut rows, &mut data, b"s/open-1", b"ios").unwrap(),
        1
    );
    assert_eq!(k::ses_handle_blocked(&rows, &data, b"ios").unwrap(), 1);
    assert_eq!(k::ses_handle_info(&rows, 0).unwrap(), 1);
    assert_eq!(
        k::ses_handle_wait(&rows, &data, b"s/open-1", 1, 1, 7, &mut waits).unwrap(),
        1
    );
    assert_eq!(k::ses_handle_deadline(&waits).unwrap(), 1000001);
    assert_eq!(
        k::ses_handle_finish(&mut rows, &data, b"s/open-1", true, 1).unwrap(),
        4294967297
    );
    assert_eq!(
        k::ses_handle_wake(&rows, &mut waits, 2, false, &mut event).unwrap(),
        2
    );
    assert_eq!(k::ses_handle_elapsed(2, 1).unwrap(), 1);
    assert!(k::ses_handle_message(3, b"s/open-1", b"launch", 42, &mut data).unwrap() > 0);
    let launch = k::ses_jobs_open(1, true).unwrap();
    assert_eq!(launch.state, 2);
    assert_eq!(k::ses_jobs_opened(&launch, true, 0, 1).unwrap().state, 4);
    let verify = k::ses_jobs_verify(1, 2, 3, 0, 42, 4).unwrap();
    assert_eq!(verify.state, 1);
    let n = k::ses_jobs_bounds(&verify, &mut data).unwrap();
    assert_eq!(&data[..n as usize], b"depth Some(0), states Some(42)");
    assert_eq!(k::ses_jobs_verified(&verify, 1).unwrap().state, 2);
    assert_eq!(k::ses_jobs_join(0, 1).unwrap(), 1);
    let mut records = [k::SesWorkRecord::default()];
    assert!(k::ses_jobs_admit(&mut records, 1, 1, 0, 42).unwrap());
    assert_eq!(k::ses_jobs_complete(&mut records, 1, 9, 1, 0).unwrap(), 2);
    assert_eq!(k::ses_jobs_result(&records, 1, 0).unwrap(), 9);
    let mut owners = [k::SesJobsPayload::default()];
    assert!(k::ses_jobs_attach(&mut owners, &rows, 1).unwrap());
    assert!(k::ses_jobs_store(&mut owners, 1, 3, 4294967300, 0, 17, b"hello", &mut data).unwrap());
    assert_eq!(owners[0].stage.start, 4294967300);
    assert_eq!(k::ses_jobs_directory(2, &mut data).unwrap(), 8);
    assert_eq!(&data[..8], b"verify-2");
    let mut rights = [k::ses_jobs_sender(1, 3).unwrap()];
    assert_eq!(rights[0].sender, 3);
    assert_eq!(k::ses_jobs_take(&mut rights, 0, 4, true).unwrap(), 3);
    assert_eq!(rights[0].checkpoint, 2);
    let mut cells = [k::ses_jobs_permit(4).unwrap()];
    assert_eq!(cells[0].generation, 5);
    assert!(k::ses_jobs_claim(&mut cells, 5, 2).unwrap());
    assert_eq!(cells[0].state, 2);
    assert_eq!(k::ses_jobs_path(b"foo", &mut data).unwrap().size, 3);
    let mut design = [k::ses_jobs_design(b"foo", &mut data).unwrap()];
    assert_eq!(design[0].names, 1);
    assert_eq!(k::ses_jobs_cache(&mut design, 2, true).unwrap(), 1);
    let mut edit = [k::SesJobsEdit::default()];
    for (parent, key, action) in [(1, &b"set_token"[..], 2), (2, b"name", 4), (2, b"value", 6)] {
        let kind = if parent == 1 { 2 } else { 1 };
        assert_eq!(
            k::ses_jobs_field(&mut edit, parent, 0, kind, 0, key).unwrap(),
            action
        );
    }
    assert_eq!(k::ses_jobs_edit(edit[0]).unwrap(), 2);
    assert!(k::ses_jobs_roles(&mut [0; 1024]).unwrap() > 0);
    assert_eq!(
        k::ses_jobs_manifest(br#"{"forma":"d"}"#, false, &mut data).unwrap(),
        1
    );
    let source = b"forma scrub\n\ntheme\n  one = #112233\n";
    assert_eq!(k::ses_jobs_lines(source).unwrap(), 3);
    let mut tape = [0; 512];
    let n = k::ses_jobs_parse(
        source,
        &mut [0; 18],
        &mut [0; 128],
        &mut [0; 128],
        &mut tape,
    )
    .unwrap();
    assert!(n > 0 && n <= 512);
    let t = &tape[..n as usize];
    let mut heads = [0; 1];
    let mut rows = [0; 8];
    assert_eq!(k::ses_jobs_index(t, &[], &mut heads, &mut rows).unwrap(), 1);
    let mut span = [0; 3];
    assert!(k::ses_jobs_resolve(t, &[], b"one", &heads, &rows, &mut span).unwrap());
    assert_eq!(span, [4, 3, 6]);
    let mut row = [0; 7];
    assert_eq!(
        k::ses_paint_offer(&row, &data, b"web", false, false, true, false, false, b"").unwrap(),
        1
    );
    assert_eq!(
        k::ses_paint_record(&mut row, &mut data, b"web", 2, b"x", b"color", 0, 0, 0).unwrap(),
        1
    );
    assert_eq!(k::ses_paint_publish(0, 2).unwrap(), 2);
    assert!(k::ses_paint_barrier(&mut row).unwrap());
}

fn valid(host: &str) -> bool {
    let mut parts = Path::new(host).components();
    matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    )
}

fn generated() {
    let mut seed = 0x70b5u64;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let alphabet = [
        ".", "/", "/", "a", "é", " ", ".", "\0", "#", "🚃", "\\", "\u{3000}", "\n", "\r", "\u{a0}",
        "\u{2028}",
    ];
    let mut s = String::new();
    let mut comparisons = 0;
    for i in 0..1_000_000 {
        s.clear();
        for _ in 0..draw(18) {
            s.push_str(alphabet[draw(alphabet.len())]);
        }
        assert_eq!(
            k::ses_handle_valid(s.as_bytes()).unwrap(),
            valid(&s),
            "{s:?}"
        );
        let host = [
            "web",
            "web#",
            "web#abc#x",
            "we",
            "web/",
            "ios",
            "web\0",
            "webé",
        ][i % 8];
        let token = draw(2) == 0;
        let guard = draw(2) == 0;
        let style = draw(2) == 0;
        let offered = host.split('#').next() == Some("web")
            && if token {
                !s.trim().is_empty() && !s.contains(['\n', '\r'])
            } else {
                !guard && style
            };
        let result = k::ses_paint_offer(
            &[],
            &[],
            host.as_bytes(),
            token,
            guard,
            style,
            false,
            false,
            s.as_bytes(),
        )
        .unwrap();
        assert_eq!(
            result,
            if offered {
                if token {
                    3
                } else {
                    1
                }
            } else {
                0
            },
            "{host:?} {s:?}"
        );
        comparisons += 2;
    }
    println!("{comparisons}");
}

fn measure(f: impl Fn(&str) -> bool) -> (u128, usize) {
    let corpus = [
        "web", "web/..", "ios", "web#alt", "a/b", "./x", "a//./.", "", "/", "..", "..a", ".b/",
        "é", "β/γ", "\\", "a//",
    ];
    let mut found = 0;
    let start = Instant::now();
    for _ in 0..62500 {
        for s in corpus {
            found += usize::from(f(black_box(s)));
        }
    }
    (start.elapsed().as_nanos(), black_box(found))
}

fn payloads(count: usize) {
    let mut seed = 0x70b5u64;
    let mut verified = 0;
    for i in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let t = (seed as u32).max(1);
        let name = format!("verify-{t}");
        let mut buf = [0; 17];
        let n = k::ses_jobs_directory(t, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], name.as_bytes(), "{t}");
        let mut owners = [k::SesJobsPayload::default()];
        let pos = seed >> 32;
        let rows = [1, pos + 24, pos, 17, 7, 0, 0, 1];
        assert!(k::ses_jobs_attach(&mut owners, &rows, 1).unwrap());
        assert_eq!((owners[0].key.start, owners[0].host.start), (pos, pos + 17));
        let field = (i % 5 + 1) as u32;
        let offset = pos + (1 << 32);
        let bytes = &seed.to_le_bytes();
        let split = i % 9;
        let mut dst = [0; 8];
        for (start, end) in [(0, split), (split, 8)] {
            assert!(
                k::ses_jobs_store(
                    &mut owners,
                    1,
                    field,
                    offset + start as u64,
                    start as u64,
                    seed,
                    &bytes[start..end],
                    &mut dst[start..end]
                )
                .unwrap(),
                "{i} {seed}"
            );
        }
        assert_eq!(&dst, bytes, "{i}");
        let r = owners[0];
        let region = [r.directory, r.url, r.stage, r.text, r.checkpoint][field as usize - 1];
        assert_eq!((region.start, region.size), (offset, 8), "{seed} {field}");
        assert_eq!(r.observed, u32::from(field == 5));
        assert_eq!(r.elapsed, if field == 3 { seed } else { 0 });
        verified += 1;
    }
    println!("{verified}");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("rust") | Some("k") => {
            let (elapsed, hits) = if std::env::args().nth(1).unwrap() == "rust" {
                measure(valid)
            } else {
                measure(|s| k::ses_handle_valid(s.as_bytes()).unwrap())
            };
            println!("{} {}", elapsed, hits);
        }
        Some("payloads") => payloads(std::env::args().nth(2).unwrap().parse().unwrap()),
        Some("skip") => {
            exercise();
            std::panic::set_hook(Box::new(|_| {}));
            for (i, name) in k::ENTRIES.iter().chain(k::ENTRIES.iter()).enumerate() {
                SKIP.store(i + 1, Ordering::Relaxed);
                assert!(std::panic::catch_unwind(exercise).is_err());
                println!("{name}");
            }
        }
        _ => generated(),
    }
}
