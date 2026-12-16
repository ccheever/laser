mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

// The two Rust types derive Debug on unit variants. Get their names
// and order directly from the pinned providers.
fn names<'a>(src: &'a str, begin: &str) -> Vec<&'a str> {
    src.split_once(begin)
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect()
}

fn main() {
    let verdicts = names(
        include_str!(concat!(env!("RUST_TREE"), "/model/src/protocol.rs")),
        "verdicts! {",
    );
    let reasons = names(
        include_str!(concat!(env!("RUST_TREE"), "/location/src/model.rs")),
        "pub enum Reason {",
    );
    assert_eq!((verdicts.len(), reasons.len()), (22, 11));
    let mut st = [0; 3];
    let mut bytes = [0; 256];
    let mut refused = 0;
    let mut seed = 0x5fa41584u32;
    let mut seen = [[false; 22]; 6];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag = seed % 6;
        let text =
            ["", "app:", "a URL with no scheme", "Δέλτα", "a\0b", "🚆"][(seed as usize >> 16) % 6];
        let fix = ["retry", "選び直す", ""][i % 3];
        let mut code = 0;
        let expected = match tag {
            0 => text.to_owned(),
            1..=3 => {
                code = (seed >> 12) % 22;
                let prefix = ["", "pre-wake turn", "deadline post", "deadline wake"][tag as usize];
                format!("{prefix} refused: {}", verdicts[code as usize])
            }
            4 => "scene emitted colour roles without --cfg exact_dynamic_colours".to_owned(),
            5 => {
                code = (seed >> 12) % 11 + 1;
                format!(
                    "open {} failed: {} ({})",
                    text,
                    reasons[code as usize - 1],
                    fix
                )
            }
            _ => unreachable!(),
        };
        seen[tag as usize][code as usize] = true;
        let n = expected.len();
        if n > 0 && seed % 13 == 0 {
            let before = (st, bytes);
            let want = k::ah_message_write(
                &mut st,
                &mut bytes[..n - 1],
                tag,
                code,
                text.as_bytes(),
                fix.as_bytes(),
            )
            .unwrap();
            assert_eq!(want, n as u64);
            assert_eq!((st, bytes), before);
            refused += 1;
        }
        let count = k::ah_message_write(
            &mut st,
            &mut bytes[..n],
            tag,
            code,
            text.as_bytes(),
            fix.as_bytes(),
        )
        .unwrap();
        assert_eq!(count, n as u64);
        assert_eq!(k::ah_message_view(&st, n as u32).unwrap(), count);
        assert_eq!(st, [tag, code, n as u32]);
        assert_eq!(&bytes[..n], expected.as_bytes());
    }
    let kinds = seen.iter().flatten().filter(|x| **x).count();
    assert_eq!(kinds, 79);
    println!("1000000 {refused} {kinds}");
}
