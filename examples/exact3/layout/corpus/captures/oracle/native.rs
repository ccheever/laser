mod lc {
    include!(concat!(env!("LC_LIB"), "/observed.rs"));
}
use crate::captures::{self as reference, Expected};
use crate::ranges::{CORPORA, Set};
fn main() {
    if let Some(name) = std::env::args().nth(1) {
        if name != "skip" {
            return entries(&name);
        }
    }
    let fixed = "1,2,3,4,5,6";
    assert_eq!(
        reference::parse_frames(7, [fixed].into_iter()),
        adapter::parse_frames(7, [fixed].into_iter()),
        "parser bypass"
    );
    let traces = traces();
    let messages = messages();
    let pairs = reference::lc_pairs();
    let mut dev = 0;
    let mut rows = 0;
    let mut samples = 0;
    for &corpus in CORPORA {
        for set in Set::BOTH {
            assert_eq!(
                adapter::path(env!("CARGO_MANIFEST_DIR"), corpus, set),
                reference::path(corpus, set)
            );
        }
        let stored = reference::load_both(corpus).unwrap();
        let [dev_file, held_file] =
            Set::BOTH.map(|set| std::fs::read_to_string(reference::path(corpus, set)).unwrap());
        let actual = adapter::parse_both(corpus, &dev_file, &held_file).unwrap();
        assert_eq!(stored, actual, "pair {corpus}");
        let mut dev_bytes = vec![0; dev_file.len() + 1];
        let mut held = vec![0; held_file.len() + 1];
        let mut lengths = [0; 2];
        let a = dev_file.split_once('\n').unwrap().1;
        let b = held_file.split_once('\n').unwrap().1;
        assert_eq!(
            lc::lc_captures_record(
                CORPORA.iter().position(|v| *v == corpus).unwrap() as u32,
                a.as_bytes(),
                b.as_bytes(),
                &mut vec![0; a.len() + b.len() + 1],
                &mut dev_bytes,
                &mut held,
                &mut lengths
            )
            .unwrap(),
            0
        );
        assert_eq!(&dev_bytes[..lengths[0] as usize], dev_file.as_bytes());
        assert_eq!(&held[..lengths[1] as usize], held_file.as_bytes());
        for (set, list) in Set::BOTH.into_iter().zip(stored) {
            for r in (0..=reference::ROTATIONS).chain([u64::MAX]) {
                assert_eq!(
                    adapter::sample(corpus, set, r),
                    reference::sample(corpus, set, r)
                );
                samples += 1;
            }
            for (seed, expected) in list {
                let doc = generate::generate(seed);
                let html = doc.browser_html();
                let measure = if corpus.captures_column_fragments() {
                    include_str!("browser-columns.mjs")
                } else if corpus.current() {
                    include_str!("browser.mjs")
                } else {
                    include_str!("browser-v2.mjs")
                };
                let digest = adapter::digest(
                    measure,
                    corpus.current().then_some(scroll_hosts::OBSERVATION),
                    &html,
                );
                assert_eq!(
                    digest,
                    reference::document_digest(corpus, &doc),
                    "seed {seed}"
                );
                assert_eq!(adapter::document_digest(corpus, &html), digest);
                rows += 1;
                if let Expected::Frames(frames) = expected {
                    let data = reference::render_frames(&frames);
                    assert_eq!(
                        adapter::parse_frames(seed, data.split('\t')).unwrap(),
                        frames,
                        "seed {seed}"
                    );
                    assert_eq!(adapter::render(&frames, false), data, "seed {seed}");
                    let compared = adapter::render(&frames, true);
                    assert_eq!(compared, reference::compared(&frames), "seed {seed}");
                    let key = if corpus.current() {
                        adapter::digest(&digest, None, &compared)
                    } else {
                        adapter::hex(data.as_bytes())
                    };
                    assert_eq!(
                        key,
                        reference::frames_digest(corpus, &digest, &frames),
                        "seed {seed}"
                    );
                    assert_eq!(adapter::frames_digest(corpus, &digest, &frames), key);
                    dev += 1;
                }
            }
        }
    }
    let mut rng = 0xdd873b66423fe48du64;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng as usize
    };
    let mut cases = [0usize; 6];
    let fields = [
        "0",
        "1",
        "-0",
        "+5",
        "-2147483648",
        "2147483647",
        "2147483648",
        "-2147483649",
        "00",
        "٣",
        "1e2",
        "+",
        "",
        "-3",
        "27",
        "4",
    ];
    let parts = [
        "",
        ";t=",
        ";c=",
        ";i=",
        ";x=",
        ";i=0,0,0,0/",
        ";t=1,2,3,4",
        ";t=0,1,2,3/4,5,6,7",
        ";c=1,2,3,4/5,6,7,8",
        ";é",
        ";c=1,1,1,1",
        ";i=0,0,-1,1",
        ";t=;i=",
        ";t=;t=",
        ";",
        ";i=1,2,3,4",
    ];
    let json_parts = [
        "null",
        "[]",
        "{}",
        "0",
        "[1,2,3,4]",
        "[1,2,3,4,5,6]",
        "[0,-1,2,3,4,5]",
        "[1.0,2,3,4,5,6]",
        "[[1,2,3,4]]",
        "[[0,1,2,3],[1,2,3,4]]",
        "[[1],2,3,4,5,6]",
        "[1,2,3,4,5,-2147483649]",
        "[1,2,3,4,5,2147483647]",
        "[1,2,3,4,5,2147483648]",
        "true",
        "[1e0,-0,3,4,5,6]",
    ];
    let keys = [
        "f", "p", "t", "i", "c", "\\u0066", "f", "f", "f", "t", "p", "z", "α", "a", "\\n", "",
    ];
    for text in [
        format!("{}1,2,3,4,5,6", "0".repeat(131073)),
        format!("1,2,3,4,5,6;c={}0,0,1,1", "1,2,3,4/".repeat(10000)),
        format!("1,2,3,4,5,6;{}", "α".repeat(40000)),
        format!("1,2,3,4,5,6;t={}0,1,-1,2", "1,2,3,4/".repeat(10000)),
        "-\t".repeat(1024) + "-",
    ] {
        assert_eq!(
            adapter::parse_frames(7, text.split('\t')),
            reference::parse_frames(7, text.split('\t'))
        );
    }
    let mut streamed = [0usize; 2];
    for i in 0..1_000_000usize {
        let seed = next() as u64;
        let mut s = String::new();
        for j in 0..(1 + next() % 3) {
            if j != 0 {
                s.push('\t');
            }
            match next() % 6 {
                0 => {
                    s.push('-');
                    continue;
                }
                1 | 2 => s.push_str("1,2,3,4,5,6"),
                3 => s.push_str("1,2,3,4,5,6,-1,2,3,4"),
                _ => {
                    for k in 0..(next() % 13) {
                        if k > 0 {
                            s.push(',');
                        }
                        s.push_str(fields[next() % 16]);
                    }
                }
            }
            for _ in 0..(next() % 4) {
                s.push_str(parts[next() % 16]);
            }
        }
        if i % 11173 == 0 {
            s.push_str(&";i=1,1,1,1".repeat(1024));
        }
        if i % 11 == 0 {
            s.push((i / 11 % 128) as u8 as char);
        }
        let expected = reference::parse_frames(seed, s.split('\t'));
        let got = adapter::parse_frames(seed, s.split('\t'));
        assert_eq!(got, expected, "frame {i} {seed} {s:?}");
        let chunks: Result<geometry::Frames, String> = s
            .split('\t')
            .map(|f| adapter::window(seed, f, 1 + i % 19))
            .collect();
        assert_eq!(chunks, expected, "chunked frame {i} {seed} {s:?}");
        streamed[chunks.is_ok() as usize] += 1;
        cases[got.is_ok() as usize] += 1;
        let mut json = if i % 4 == 0 {
            json_parts[next() % 16].to_owned()
        } else {
            let mut x = String::from("{");
            let n = next() % 9;
            for j in 0..n {
                if j != 0 {
                    x.push(',');
                }
                x += &format!("\"{}\":{}", keys[next() % 16], json_parts[next() % 16]);
            }
            x.push('}');
            x
        };
        if i % 13 == 0 {
            json = format!("{}null{}", "[".repeat(i % 135), "]".repeat(i % 135));
        }
        let mut bytes = json.into_bytes();
        if i % 7 == 0 {
            let p = next() % bytes.len();
            bytes[p] = (i / 7) as u8;
        }
        if let Ok(value) = serde_json::from_slice(&bytes) {
            let expect = browser::frame(&value);
            let actual = adapter::frame(&bytes);
            assert_eq!(actual, expect, "browser {i} {bytes:?}");
            cases[2 + actual.is_ok() as usize] += 1;
        } else {
            let mut dst = vec![0; bytes.len() + 18];
            let mut key = vec![0; bytes.len()];
            assert_eq!(
                lc::lc_browser_frame(&bytes, &mut vec![0; bytes.len()], &mut key, &mut dst)
                    .unwrap(),
                -2,
                "invalid {i} {bytes:?}"
            );
            cases[2] += 1;
        }
        let mut field = vec![0; if i % 4 == 0 { next() % 70 } else { 32 }];
        for v in &mut field {
            *v = b"0123456789abcdef"[next() % 16];
        }
        if i % 3 == 0 && !field.is_empty() {
            let j = next() % field.len();
            field[j] = (i / 3) as u8;
        }
        let ok = std::str::from_utf8(&field).is_ok_and(reference::is_digest);
        assert_eq!(
            lc::lc_captures_is_digest(&field).unwrap(),
            ok,
            "digest {i} {field:?}"
        );
        cases[4 + ok as usize] += 1;
    }
    assert!(cases.iter().all(|v| *v > 0));
    println!(
        "{}",
        serde_json::json!({"unix_paths":unix_paths(),"streamed_bytes":wide_frame(),"streamed_err_ok":streamed,"line_invalid_eof_ok":lines(),"properties_value_err_ok":controls(),"messages_styles_rotation_err_ok":messages,"child_traces":traces,"pairs":pairs,"development":dev,"documents":rows,"rotations":samples,"stored_err_ok":cases[..2],"browser_err_ok":cases[2..4],"digest_err_ok":cases[4..]})
    );
}

// Advance the real decoder beyond 2^32 using the same read-only page.
// A run of leading zeros has the same value as the one-zero Rust control.
fn wide_frame() -> u64 {
    let zeros = [b'0'; 65536];
    let mut state = [0; 10];
    let mut numbers = [0; 14];
    let mut events = [0; 5];
    for _ in 0..65536 {
        assert_eq!(
            lc::lc_captures_piece(&zeros, false, &mut state, &mut numbers, &mut events).unwrap(),
            0
        );
    }
    assert_eq!(state[0], 1u64 << 32);
    let status =
        lc::lc_captures_piece(b",0,0,0,0,0", true, &mut state, &mut numbers, &mut events).unwrap();
    assert_eq!(status, 0);
    let stock = reference::parse_frames(7, ["0,0,0,0,0,0"].into_iter()).unwrap();
    let frame = stock[0].as_ref().unwrap();
    assert_eq!(state[8], 1);
    assert_eq!(numbers[..4], frame.rect);
    assert_eq!(numbers[4..6], frame.scroll);
    state[0]
}

// Both reference and adapter write only inside the diagnostic directory.
fn unix_paths() -> usize {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
    let names = [
        b"\xff.dat".as_slice(),
        b"a.dat/.",
        b"x//.//.",
        b"./.x/./",
        b"abc/..",
        b"/./",
        b"abc//./xyz.../.",
    ];
    for bytes in names {
        let path = Path::new(OsStr::from_bytes(bytes));
        let expected = path.with_extension("tmp-321");
        let mut output = [0; 128];
        let n = lc::lc_captures_temporary(bytes, 321, &mut output).unwrap();
        assert_eq!(&output[..n as usize], expected.as_os_str().as_bytes());
    }
    let dir = std::env::var("LC_CHILD").unwrap();
    let path = Path::new(&dir).join(OsStr::from_bytes(names[0]));
    reference::atomic_write(&path, "original").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"original");
    adapter::atomic_write(&path, "replaced").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"replaced");
    std::fs::remove_file(path).unwrap();
    names.len()
}
