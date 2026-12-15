use std::hint::black_box;
use std::time::Instant;
include!(env!("AT_BIND"));
include!("adapter/world.rs");

fn corpus() -> Vec<String> {
    let source = include_str!(env!("AT_WORLD"));
    let mut cases = Vec::new();
    for line in source.lines() {
        if let Some((_, tail)) = line
            .split_once("assert_eq!(world_stem(\"")
            .or_else(|| line.split_once("assert!(world_stem(\""))
        {
            cases.push(tail.split('"').next().unwrap().to_owned());
        }
    }
    assert_eq!(cases.len(), 7);
    cases.extend(
        [
            "a",
            "Z",
            "_",
            "exact-game-",
            "exact-game",
            "exact-game--",
            " exact-game-9 ",
            "exact-game-exact-game-x",
            "\u{2003}z\u{85}",
            "\u{a0}x\r\n",
            " _9-0AZaz ",
            " ",
            "a\0",
            "-z",
            "Aé",
            "a b",
            "@",
            "[",
            "`",
            "{",
            "a/",
            "a:",
            "^",
            "b0",
            "b9",
            "exact-game_",
            "         abc",
            "        exact-game",
            "    exact-game-ab",
        ]
        .map(str::to_owned),
    );
    cases
}

fn sample(i: u32, state: &mut u64) -> String {
    let mut s = [
        "",
        "exact-game-",
        "\u{2000}",
        "x",
        "9",
        " exact-game-",
        "_",
        "EXACT",
    ][i as usize % 8]
        .to_string();
    let alphabet = b"azAZ_09x-. /\t\n\x00";
    for _ in 0..(i / 8) % 23 {
        *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        s.push(alphabet[(*state >> 32) as usize % alphabet.len()] as char);
    }
    s
}

fn main() {
    let mut cases = corpus();
    let mut seed = 19;
    if let Some(mode) = std::env::args().nth(1) {
        let f = if mode == "k" {
            world_stem
        } else {
            exact_android_tool::world_stem
        };
        let start = Instant::now();
        for _ in 0..10000 {
            for s in &cases {
                let _ = black_box(f(black_box(s)));
            }
        }
        println!(
            "{} {} {}",
            mode,
            cases.len() * 10000,
            start.elapsed().as_nanos()
        );
        return;
    }
    let mut total = 0;
    for i in 0..1000000 {
        let s = sample(i, &mut seed);
        assert_eq!(world_stem(&s), exact_android_tool::world_stem(&s), "{s:?}");
        if i < 40 {
            cases.push(s);
        }
        total += 1;
    }
    eprintln!("COUNT world_stem {total}");
    for s in cases {
        let ans = exact_android_tool::world_stem(&s);
        assert_eq!(world_stem(&s), ans, "{s:?}");
        let span = match ans {
            Ok(v) => {
                let end = s.trim_end().len() as u64;
                ((end - v.len() as u64) << 32) | end
            }
            Err(e) if e.starts_with("invalid world") => 1u64 << 32,
            Err(e) if e.contains("invalid shader") => 2u64 << 32,
            Err(e) => panic!("{e}"),
        };
        println!(
            "{} {span}",
            s.as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
    }
}
