include!(env!("ST_PRIVATE"));
#[path = "lex.rs"]
mod lexical;
use exact_game_scene_text as reference;
use std::{env, hint::black_box, time::Instant};
mod lex_limits;
mod cycles;
mod colors;
mod keyed;
mod bounds;
mod reports;
mod controls;
mod projection;
mod panel;
mod edit_generated;
mod edit_cases;
mod exact;
mod grammar;
#[path = "near.rs"]
mod near_oracle;
mod numbers;
mod shape;
mod transport;
mod k {
    include!(env!("ST_ABI"));
}

fn path(s: &str) -> Result<String, reference::Refusal> {
    let mut buf = vec![0; s.len()];
    let n = k::st_canonical_path(s.as_bytes(), &mut buf).unwrap();
    if n == -1 {
        return Err(reference::Refusal {
            path: s.into(),
            why: reference::Unwritable::Path,
            refusals: vec![],
        });
    }
    assert!(n >= 0);
    buf.truncate(n as usize);
    Ok(String::from_utf8(buf).unwrap())
}

fn random(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed as usize
}

fn generate(seed: &mut u64) -> String {
    let words = [
        "x",
        "X1",
        "_",
        "9",
        "0",
        "01",
        "a.b",
        "9.z",
        "2r",
        "",
        "a::b",
        "é",
        "\0",
        "+1",
        "x:",
        "-1",
        "18446744073709551615",
        "18446744073709551616",
    ];
    let mut s = String::new();
    for i in 0..random(seed) % 7 {
        if i > 0 {
            s.push('/')
        }
        s.push_str(words[random(seed) % words.len()]);
    }
    s
}

fn paths() -> Vec<String> {
    let src = include_str!(env!("ST_EDIT"));
    let mut paths: Vec<String> = src
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| s.contains('/') && !s.contains('\n') && !s.contains('\\'))
        .map(str::to_owned)
        .collect();
    for s in [
        "",
        "Light",
        "A/a",
        "_/_",
        "A::B/x.00/x_0/000",
        "a:1/b",
        "A::/b",
        "a/b/0000000000000000000000",
        "a/b/18446744073709551615",
        "a/b/18446744073709551616",
        "a/b/18446744073709551620",
        "a/b/18446744073709551619",
        "a/..",
        "a/0a",
        "a/1.",
        "a/b/",
        "a/b//x",
        "a/b/0",
        "a/b/00123",
    ] {
        paths.push(s.into());
    }
    for i in 0..=255u8 {
        for format in [
            format!("{}/k", i as char),
            format!("X/a{}", i as char),
            format!("x/0/0{}", i as char),
        ] {
            paths.push(format);
        }
    }
    for n in [15, 16, 17] {
        paths.push(format!("x/{}y", "y.".repeat(n - 1)));
    }
    let mut seed = 973;
    paths.extend((0..100).map(|_| generate(&mut seed)));
    paths.sort();
    paths.dedup();
    paths
}

fn main() {
    let mode = env::args().nth(1).unwrap();
    if mode == "lex-limits" {
        return lex_limits::run(&env::args().nth(2).unwrap(), 0);
    }
    if mode == "exact" || mode == "genexact" {
        return exact::run(mode == "exact");
    }
    if mode=="meta" || mode=="genmeta" {return shape::meta(mode=="meta")}
    if mode=="types" {return shape::types()}
    if mode=="controls" || mode=="gencontrols" {return controls::run(mode=="controls")}
    if mode=="reports" {return reports::record()}
    if mode=="colors" || mode=="gencolors" {return colors::run(mode=="colors")}
    if mode=="keyed" || mode=="genkeyed" {return keyed::run(mode=="keyed")}
    if mode=="bounds" || mode=="genbounds" {return bounds::run(mode=="bounds")}
    if mode == "cycles" {
        return cycles::record();
    }
    if mode == "shapes" || mode == "genstructure" {
        return shape::run(mode == "shapes");
    }
    if mode=="projection" || mode=="genprojection" {return projection::run(mode=="projection")}
    if mode=="panel" || mode=="genpanel" {return panel::run(mode=="panel")}
    if mode == "reasons" {return edit_cases::record()}
    if mode == "genedits" { return edit_generated::generate(); }
    if mode == "edits" {
        return grammar::edits();
    }
    if mode == "grammar" {
        return grammar::record();
    }
    if mode == "gengrammar" {
        return grammar::generate();
    }
    if mode == "transport" {
        return transport::record();
    }
    if mode == "gentransport" {
        return transport::generate();
    }
    if mode == "gennear" {return near_oracle::generate()}
    if mode == "near" {
        return near_oracle::record();
    }
    if mode == "numbers" || mode == "gennumbers" {
        return numbers::run(mode == "numbers");
    }
    if mode == "lex" {
        lexical::record()
    } else if mode == "genlex" {
        lexical::generate()
    } else if mode == "record" {
        for s in paths() {
            let r = reference::canonical_path(&s);
            assert_eq!(r, path(&s), "{s:?}");
            let mut bytes = vec![];
            bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            bytes.extend((r.as_ref().map_or(-1, |x| i32::try_from(x.len()).unwrap())).to_le_bytes());
            bytes.extend(s.bytes());
            if let Ok(answer) = r {
                bytes.extend(answer.bytes());
            }
            for b in bytes {
                print!("{b:02x}")
            }
            println!();
        }
    } else if mode == "random" {
        let mut seed = 1183004;
        let mut total = 0;
        for _ in 0..1_000_000 {
            let s = generate(&mut seed);
            assert_eq!(reference::canonical_path(&s), path(&s), "{s:?}");
            total += 1;
        }
        println!("{total}");
    } else {
        let f = if mode == "K" {
            path
        } else {
            reference::canonical_path
        };
        let mut count = 0;
        let start = Instant::now();
        for _ in 0..100_000 {
            for s in [
                "Light/clear/colour/00",
                "mod_a::Row/lamp.3/_/000120",
                "Light//sun",
                "Light/storm/mode/edge",
            ] {
                let result = black_box(f(black_box(s)));
                count += result.map_or(1, |s| s.len());
            }
        }
        println!("{} {count}", start.elapsed().as_nanos());
    }
}
