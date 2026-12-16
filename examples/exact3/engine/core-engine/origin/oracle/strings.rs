include!("abi/origin.rs");
include!("sources.in");
fn main() {
    let mut seed = 0xc018_9151u32;
    let mut invalid = 0;
    let mut n = 0;
    let corpus: &[&[u8]] = &[
        b"",
        b"/",
        b"/detail",
        b"TrUe",
        b"Password",
        b"MARKDOWN",
        b"log",
        b"blog",
        b"menu log",
        b"log\nstatus",
        b"\x0blog",
        b"\xff",
        b"\x00",
        b"\xed\xa0\x80",
        "🍂".as_bytes(),
    ];
    let mut input = Vec::new();
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..=i % 4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            input.extend_from_slice(corpus[seed as usize % corpus.len()]);
        }
        if seed & 8 == 0 {
            input.push((seed >> 17) as u8);
        }
        if i % 127 == 0 {
            input.extend(0u8..=255);
        }
        let (url, word) = match std::str::from_utf8(&input) {
            Err(_) => {
                invalid += 1;
                (0, 255)
            }
            Ok(s) => {
                let url = match s {
                    "" => 1,
                    "/" => 2,
                    _ => 3,
                };
                let word = if s.eq_ignore_ascii_case("password") {
                    1
                } else if s.eq_ignore_ascii_case("true") {
                    2
                } else if s.eq_ignore_ascii_case("markdown") {
                    3
                } else if s.split_ascii_whitespace().any(|w| w == "log") {
                    4
                } else {
                    0
                };
                (url, word)
            }
        };
        assert_eq!(
            (
                ce_origin_url(&input).unwrap(),
                ce_origin_keyword(&input).unwrap()
            ),
            (url, word),
            "{input:?}"
        );
        let name = match i % 23 {
            0..=11 => RUNNER_OWNED_SOURCES[i % 23].as_bytes(),
            12 => b"exactAccount",
            13 => b"exactSignIn",
            14 => b"exactSignOut",
            _ => input.as_slice(),
        };
        let fetch = seed & 32 != 0;
        let module = seed & 64 != 0;
        let valid = std::str::from_utf8(name);
        let app = !fetch && !module && valid.is_ok_and(|s| !host_owned_source(s));
        let candidate = if seed & 128 == 0 { name } else { &input };
        let opened = seed & 256 != 0;
        let present = seed & 512 != 0;
        let action = if !opened {
            0
        } else if !present || valid.is_err() {
            3
        } else if name == candidate {
            2
        } else {
            1
        };
        assert_eq!(
            (
                ce_own_app_sources(name, fetch, module).unwrap(),
                ce_has_app_sources(name, fetch, module).unwrap(),
                ce_act_by_name(opened, present, name, candidate).unwrap()
            ),
            (app, app, action),
            "{i} {name:?} {candidate:?} {seed}"
        );
        n += 1;
    }
    println!("{n} {invalid}");
}
