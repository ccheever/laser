// Compare the two text-to-type operations and public display on the same
// types in the original crate and the integrated adapter.
use crate::Ty;
use contract_types::Ty as Original;

pub fn run() {
    let mut seed = 0xcea95b48u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let names = [
        "number",
        "string",
        "bool",
        "Router",
        "Entry",
        "Geometry",
        "SharedFiles",
        "list<Entry>",
        "list<string>",
        "list<number>",
        "option<string>",
        "option<number>",
        "number | string",
        "any",
        "",
        "λ",
        "list",
        "option",
        ">",
        " ",
        "<",
        "\0",
        "\n",
        "\u{200b}",
        "💛",
    ];
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut s = names[next() % names.len()].to_owned();
        if i % 4 != 0 {
            for _ in 0..next() % 5 {
                let part = names[next() % names.len()];
                match next() % 5 {
                    0 => s = format!("list<{s}>"),
                    1 => s = format!("option<{s}>"),
                    2 => s.push(char::from((i % 256) as u8)),
                    3 => s.push(char::from_u32(next() as u32 % 0x110000).unwrap_or('\u{fffd}')),
                    _ => s.push_str(part),
                }
            }
        }
        if i % 65536 == 0 {
            s.push_str(&"X".repeat(65536));
        }
        let source = names[next() % names.len()];
        let tag = next() % 6;
        macro_rules! observe {
            ($t:ident) => {{
                let ty = match tag {
                    0 => $t::Enum(vec![s.clone(), source.into()]),
                    1 => $t::BoundedList(Box::new($t::from_roster(source)), i),
                    2 => $t::Record(s.clone()),
                    3 => $t::List(Box::new($t::Unknown)),
                    _ => $t::from_roster(source),
                };
                (
                    format!("{:?}", $t::from_roster(&s)),
                    ty.matches_roster(&s),
                    ty.to_string(),
                )
            }};
        }
        assert_eq!(
            observe!(Original),
            observe!(Ty),
            "case {i} {s:?} {source:?} {tag}"
        );
        count += 1;
    }
    println!("{count}");
}
