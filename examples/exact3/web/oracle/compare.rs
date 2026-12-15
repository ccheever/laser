//! Native differential, input generator and paired workload for the same APIs.
#[path = "adapter/lib.rs"]
mod adapter;
use exact_static_web::route_embed as stock;
use std::hint::black_box;
use std::time::Instant;

mod raw {
    include!(env!("BINDINGS"));
}

fn from_hex(s: &str) -> String {
    String::from_utf8(
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect(),
    )
    .unwrap()
}

struct Case {
    kind: u32,
    hash: String,
    text: String,
    expected: String,
}

fn emit(k: bool, kind: u32, hash: &str, s: &str) -> String {
    if k {
        match kind {
            0..=2 => adapter::embed_adapter(kind.into(), s),
            3 => adapter::shadow_css(s),
            4 => adapter::light_scope_css(hash, s),
            _ => unreachable!(),
        }
    } else {
        match kind {
            0 => stock::embed_adapter(stock::HistoryMode::Document, s),
            1 => stock::embed_adapter(stock::HistoryMode::Memory, s),
            2 => stock::embed_adapter(stock::HistoryMode::Hash, s),
            3 => stock::shadow_css(s),
            4 => stock::light_scope_css(hash, s),
            _ => unreachable!(),
        }
    }
}

fn batch() -> Vec<Case> {
    let rows = include_str!("vectors.tsv");
    let mut cases = Vec::new();
    for row in rows.lines() {
        let v = row.split('\t').collect::<Vec<_>>();
        let mut hash = String::new();
        let kind = match v[0] {
            "history" => v[1].parse().unwrap(),
            "light" => {
                hash = from_hex(v[1]);
                4
            }
            "shadow" => 3,
            "defaults" => continue,
            _ => unreachable!(),
        };
        cases.push(Case {
            kind,
            hash,
            text: from_hex(v[2]),
            expected: from_hex(v[3]),
        });
    }
    cases
}

fn bench(cases: &[Case], use_k: bool, repeats: usize) {
    // All input parsing, reference checks and console IO are outside the clock.
    let mut sum = 0xcbf29ce484222325u64;
    let start = Instant::now();
    for _ in 0..repeats {
        for c in cases {
            let bytes = emit(black_box(use_k), c.kind, &c.hash, &c.text);
            for &b in black_box(bytes.as_bytes()) {
                sum = (sum ^ u64::from(b)).wrapping_mul(0x100000001b3);
            }
        }
    }
    let nanos = start.elapsed().as_nanos();
    let mut largest = 0;
    let mut total = 0;
    for c in cases {
        let bytes = emit(use_k, c.kind, &c.hash, &c.text);
        assert_eq!(bytes, c.expected);
        largest = largest.max(bytes.capacity());
        total += bytes.capacity();
    }
    println!("{nanos} {sum} {} {largest} {total}", cases.len() * repeats);
}

fn random(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state as usize
}

fn grammar(count: usize) {
    let mut state = 0x1212_0023_4ac0_u64;
    let mut good = 0;
    let mut invalid = 0;
    let pieces = [
        ":root",
        "html,body",
        "@media (min-width",
        "@media (min-width:",
        ":",
        "html,bod",
        ":roo",
        "@media (min-widt",
        "@container",
        "}",
        "{",
        "/*",
        "*/",
        "\r\n",
        "#",
        "🪴",
        "文",
        "α",
        "\\",
        "\"",
        "?",
        "/",
        "<style>",
        "\u{2028}",
        "\u{2029}",
        "",
        ":",
        "html,body",
        ":root",
    ];
    let mut bytes = Vec::with_capacity(256);
    for case in 0..count {
        bytes.clear();
        let parts = random(&mut state) % 17;
        for _ in 0..parts {
            let index = random(&mut state) % (pieces.len() + 4);
            match index {
                i if i < pieces.len() => bytes.extend_from_slice(pieces[i].as_bytes()),
                i if i == pieces.len() => bytes.push(random(&mut state) as u8),
                _ => bytes.push((random(&mut state) % 32) as u8),
            }
        }
        let mode = (case % 3) as u32;
        let hash = pieces[random(&mut state) % pieces.len()];
        if let Ok(s) = std::str::from_utf8(&bytes) {
            for op in [mode, 3, 4] {
                assert_eq!(
                    emit(true, op, hash, s),
                    emit(false, op, hash, s),
                    "case {case}, kind {op}, hash {hash:?}, input {s:?}"
                );
            }
            good += 1;
        } else {
            let mut out = [0; 32];
            let j = raw::web_embed_adapter(mode, &bytes, &mut out).unwrap();
            let a = raw::web_shadow_css(&bytes, &mut out).unwrap();
            let b = raw::web_light_scope_css(hash.as_bytes(), &bytes, &mut out).unwrap();
            let h = raw::web_light_scope_css(&bytes, b"", &mut out).unwrap();
            assert_eq!([j, a, b, h], [-2; 4], "case {case}, input {bytes:?}");
            invalid += 1;
        }
    }
    println!("{good} {invalid}");
}

fn window_boundaries() -> usize {
    let mut runs = 0;
    for n in [65535, 65536, 65537, 131099] {
        let hash = "q".repeat(n);
        let css = ":root".repeat(n / 5 + 1);
        for (h, text) in [("", &hash[..]), (&hash[..], ""), (&hash[..], &css[..])] {
            for op in 0..=4 {
                assert_eq!(
                    emit(true, op, h, text),
                    emit(false, op, h, text),
                    "{op} at {n}"
                );
                runs += 1;
            }
        }
    }
    for word in [
        "html,body",
        ":root",
        "@media (min-width:",
        "@media (min-width:root",
        "@media (min-widthhtml,body",
        "🪴",
        "\"\t\n",
    ] {
        for split in 0..=word.len() {
            let text = format!("{}{word}{}", "a".repeat(65504 - split), "🌐".repeat(12));
            for op in 0..=4 {
                assert_eq!(
                    emit(true, op, &text, &text),
                    emit(false, op, &text, &text),
                    "{op} cut at {split} in {word:?}"
                );
                runs += 1;
            }
        }
    }
    runs
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let cases = batch();
    if args[1] == "bench" {
        bench(&cases, args[2] == "k", args[3].parse().unwrap());
        return;
    }
    assert_eq!(
        adapter::HistoryMode::default() as u32,
        stock::HistoryMode::default() as u32
    );
    let default = adapter::EmbedBuild::default();
    let expected = stock::EmbedBuild::default();
    assert_eq!(default.history as u32, expected.history as u32);
    assert_eq!(default.custom_element, expected.custom_element);
    for c in &cases {
        for k in [true, false] {
            assert_eq!(emit(k, c.kind, &c.hash, &c.text), c.expected);
        }
    }
    print!("{} ", window_boundaries());
    grammar(args[1].parse().unwrap());
}
