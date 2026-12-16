use exact_game_android::chosen;
use std::path::PathBuf;
#[allow(dead_code)]
mod bake {
    include!(env!("GA_BAKE_FIXTURE"));
}
mod k {
    include!(env!("GA_API"));
}
#[derive(PartialEq, Debug)]
enum Plan {
    Error(u32),
    Verify,
    Write(String, PathBuf, Option<PathBuf>),
    Directory,
}
include!(env!("GA_ARGS"));

fn laser(args: &[String]) -> Plan {
    let mut s = Default::default();
    for i in 0..args.len().max(1) {
        s = k::ga_bake(
            &s,
            args.get(i).map_or("", String::as_str).as_bytes(),
            i as u32,
            args.len() as u32,
        )
        .unwrap();
        if s.error != 0 {
            return Plan::Error(s.error);
        }
    }
    let at = |n: u32| args[n as usize - 1].clone();
    match s.mode {
        0 => Plan::Directory,
        1 => Plan::Verify,
        2 => Plan::Write(
            at(s.game),
            at(s.path).into(),
            (s.meta != 0).then(|| at(s.meta).into()),
        ),
        _ => unreachable!(),
    }
}
fn main() {
    let games = [bake::drift().registered, bake::greybox().registered];
    let mut state = 901u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 8
    };
    let mut checked = 0;
    let mut errors = [0u32; 6];
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap() {
        let mut word = String::new();
        for _ in 0..next() % 15 {
            word.push(char::from_u32(next() % 0x110000).unwrap_or('λ'));
        }
        if i % 103 == 0 {
            word = "x".repeat(4096);
        }
        if i < 256 {
            word = char::from(i as u8).to_string();
        }
        let tokens = [
            "--game", "--verify", "--meta", "--out", "drift", "greybox", "", "\n\0", &word,
        ];
        let n = (next() % 16) as usize;
        let args: Vec<_> = (0..n)
            .map(|pos| {
                {
                    if pos == 0 && i % 2 == 0 {
                        "--game"
                    } else if pos % 2 == 0 && i % 3 == 0 {
                        ["--game", "--meta", "--out"][(next() % 3) as usize]
                    } else {
                        tokens[next() as usize % tokens.len()]
                    }
                }
                .to_owned()
            })
            .collect();
        let want = stock(&args);
        let got = laser(&args);
        assert_eq!(want, got, "case {i} {args:?}");
        if let Plan::Error(code) = got {
            errors[code as usize] += 1;
        }
        let name = if i % 3 == 0 {
            tokens[(next() % 9) as usize]
        } else {
            &word
        };
        let expected = find_game(name).ok().map(|g| g.registered.name);
        let found = k::ga_game(name.as_bytes()).unwrap();
        assert_eq!(
            found.checked_sub(1).map(|j| games[j as usize].name),
            expected,
            "{name:?}"
        );
        let query = (i % 11 != 0).then_some(name);
        let selected = games
            .iter()
            .find(|g| k::ga_choose(name.as_bytes(), g.name.as_bytes(), query.is_some()).unwrap());
        assert_eq!(
            selected.map(|g| g.name),
            chosen(&games, query).ok().map(|g| g.name),
            "{query:?}"
        );
        checked += 1;
    }
    assert!(errors[1..].iter().all(|n| *n != 0));
    println!(
        "CLI, game lookup and registration comparisons each {checked}, refusal counts {errors:?}"
    );
}
