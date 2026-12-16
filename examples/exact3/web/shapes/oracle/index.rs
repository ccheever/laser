mod ancestry;
// The stock method assigns the ID. Only the oracle can inspect the map.
use std::{cell::RefCell, collections::BTreeMap, fmt::Write};
mod exact_plan {
    #[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
    pub struct ActionsId(pub u32);
}
#[derive(Default)]
struct Shapes {
    groups: String,
    sites: BTreeMap<usize, Site>,
    bodies: RefCell<BTreeMap<(Option<exact_plan::ActionsId>, String), usize>>,
}
struct Site {
    fast: bool,
}
impl Shapes {
    fn group_data(&self) -> String {
        self.groups.clone()
    }
}
include!("stock-index.rs");
mod bridge {
    include!("bridge.rs");
}

fn snapshot(shapes: &Shapes) -> String {
    let mut text = String::new();
    for ((action, body), id) in shapes.bodies.borrow().iter() {
        write!(
            text,
            "{}{:010}{id:010}{:010}{body}",
            action.is_some() as u8,
            action.map_or(0, |v| v.0),
            body.len()
        )
        .unwrap();
    }
    text
}

fn check(record: bool, args: &[u32], state: &str, key: &str, want: &str) {
    if record {
        let hex = |s: &str| s.bytes().map(|v| format!("{v:02x}")).collect::<String>();
        println!(
            "73\t{}\t0,{},{}\t{}{}\t{}",
            args.iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(","),
            state.len(),
            state.len() + key.len(),
            hex(state),
            hex(key),
            hex(want)
        );
    } else {
        assert_eq!(
            bridge::emit(73, args, &[state, key]),
            want,
            "mode {args:?} key {key:?}"
        );
    }
}

include!("current.rs");
include!("index-bench.rs");
include!("document-index.rs");
include!("piece.rs");

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return benchmark();
    }
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let record = count == 0;
    let mut shapes = Shapes::default();
    let mut docs = Shapes::default();
    let mut sites = BTreeMap::new();
    let mut seed = 0x438ac17bu32;
    let mut completed = 0usize;
    for i in 0..if record { 32 } else { count } {
        document_index(record, i, &mut docs, &mut sites);
        ancestry::compare(record, i);
        piece(record, i);
        if i % 16 == 0 {
            shapes = Shapes::default();
        }
        let before = snapshot(&shapes);
        shapes.groups = if i % 13 == 0 {
            String::new()
        } else {
            r#"[[1,"<!-->"]]"#.into()
        };
        shapes.sites.insert(i % 3, Site { fast: i % 5 == 1 });
        let mut args = vec![1, (i % 2) as u32, (i % 7) as u32];
        args.extend(shapes.sites.values().map(|s| s.fast as u32));
        let js = shapes.runtime(i % 7, i % 2 != 0);
        check(record, &args, &before, &shapes.groups, &js);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut action = match i % 8 {
            0 | 2 | 4 => None,
            1 | 3 => Some(0),
            5 => Some(u32::MAX),
            _ => Some(seed % 19),
        };
        let mut body = match i % 8 {
            0 | 1 | 2 | 3 => "same".to_owned(),
            4 => String::new(),
            5 => "ä😀\0\n".into(),
            _ => format!("(s){{return {}}}", seed),
        };
        if i % 16 >= 8 {
            action = if seed & 1 == 0 {
                None
            } else {
                Some(seed >> 16)
            };
            body = format!(
                "{}{}{}",
                ["", "0", "\0", "a", "ab", "é", "𐐀", "\n"][(seed as usize >> 4) % 8],
                seed % 100,
                "x".repeat((seed % 26) as usize)
            );
        }
        let old = shapes.bodies.borrow().len();
        let name = shapes.function(action.map(exact_plan::ActionsId), body.clone());
        let want = if shapes.bodies.borrow().len() == old {
            format!("H{name}")
        } else {
            format!("I{name}\n{}", snapshot(&shapes))
        };
        check(
            record,
            &[0, action.is_some() as u32, action.unwrap_or(0)],
            &before,
            &body,
            &want,
        );
        completed += 1;
    }
    if !record {
        println!("{completed}");
    }
}
