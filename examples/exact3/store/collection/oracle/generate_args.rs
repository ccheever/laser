fn vector(name: &str, b: &[u8]) {
    assert_eq!(name, "cli");
    assert_eq!(k::col_case_cli(b), Ok(true), "CLI Rust vector {b:?}")
}
fn main() {
    use rows::{Edit, Layout, Shape};
    let mut r = Stream(0x6772_616d_6d61_7201);
    let mut n = 0;
    for i in 0..N {
        let mut args = vec![r.word()];
        for choices in [
            &["pace", "read", "sync", "pace", "pace", "pace"][..],
            &["native", "sqlite"],
            &["small", "large", "mixed"],
            &["inline", "apart"],
            &["1", "0", "+02", "18446744073709551615"],
            &["3000", "24000"],
            &["field", "same", "body", "resize"],
            &["1", "10", "100", "100"],
            &["0", "50", "100", "200"],
            &["0", "1", "300", "301", "+27", "-1", "18446744073709551616"],
        ] {
            args.push(choices[r.pick(choices.len())].to_owned())
        }
        if args[1] != "pace" {
            args.truncate(7)
        } else if r.pick(2) == 0 {
            args.pop();
        }
        for _ in 0..r.pick(4) {
            let j = r.pick(args.len());
            args[j] = if i % 3 == 0 {
                format!("{}", r.next())
            } else {
                r.word()
            };
        }
        match r.pick(8) {
            0 => args.truncate(r.pick(args.len())),
            1 => args.push(r.word()),
            _ => {}
        }
        drive::check(args);
        for (group, choices) in [
            &["inline", "apart"][..],
            &["small", "large", "mixed"],
            &["field", "same", "body", "resize"],
            &["native", "sqlite"],
        ]
        .iter()
        .enumerate()
        {
            let mut word = r.word();
            if r.pick(3) == 0 {
                word = choices[r.pick(choices.len())].to_string()
            }
            let tag = match group {
                0 => word.parse::<Layout>().ok().map(|v| v as u8),
                1 => word.parse::<Shape>().ok().map(|v| v as u8),
                2 => word.parse::<Edit>().ok().map(|v| v as u8),
                _ => store::Backend::ALL
                    .into_iter()
                    .find(|b| b.name() == word)
                    .map(|b| b as u8),
            };
            let v = [
                &[u8::try_from(group).unwrap(), tag.unwrap_or(255)][..],
                word.as_bytes(),
            ]
            .concat();
            assert_eq!(
                k::col_case_probe_tag(&v),
                Ok(true),
                "group {group} {word:?}"
            );
        }
        n += 1;
    }
    for name in ["cli", "layout", "shape_name", "edit", "backend"] {
        println!("{name} {n}")
    }
}
