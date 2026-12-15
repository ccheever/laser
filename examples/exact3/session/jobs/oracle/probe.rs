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
    for i in 0..500_000 {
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
    }
    println!("1000000");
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
        Some("skip") => {
            exercise();
            std::panic::set_hook(Box::new(|_| {}));
            for (i, name) in k::ENTRIES.iter().enumerate() {
                SKIP.store(i + 1, Ordering::Relaxed);
                assert!(std::panic::catch_unwind(exercise).is_err());
                println!("{name}");
            }
        }
        _ => generated(),
    }
}
