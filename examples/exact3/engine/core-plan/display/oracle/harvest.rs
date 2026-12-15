include!("vector.rs");
include!("style.rs");
// Use the complete style roster walked by schema_entries_have_one_disposition_and_no_stale_positive_rows.
use exact_core_plan::{tier2_carried_style, vocab::StyleId};

fn main() {
    tier2();
    style();
    let mut ids = StyleId::ALL.map(|s| s as u32).to_vec();
    ids.extend([256, 65535, 65536, u32::MAX]);
    let mut seed = 0x1709u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ids.push(seed);
    }
    for id in ids {
        println!("carried\t{id}\t{}", u8::from(tier2_carried_style(id)));
    }
}

include!("adapter/projection.rs");
use exact_core_plan as cp;
use exact_plan::{BindingKind, BindingsRange, BindingsRow, Code, NodesRow, Opcode};

fn diagnostic(rows: &[cp::Tier2Promotion]) {
    let q = Query::diagnostic(rows.iter().map(|r| (r.node, r.property, r.reason)));
    let text = cp::format_tier2_promotion_diagnostic(rows);
    println!("{}", q.vector(3, size(text.len()), &[], text.as_bytes()));
}

fn promotions(p: &Plan, skip: BTreeSet<u32>) {
    let q = Query::tier2(p, &skip);
    let mut words = vec![];
    let rows = cp::tier2_text_promotions(p, &skip);
    for r in &rows {
        let id = StyleId::ALL
            .into_iter()
            .find(|s| s.name() == r.property)
            .unwrap() as u32;
        let reason = if r.reason == "non-atomic inline box edges" {
            256
        } else {
            256 + id
        };
        words.extend([r.node, id, reason]);
        for (key, value) in [(id, r.property), (reason, r.reason)] {
            println!(
                "{}",
                Query {
                    a: vec![key],
                    text: vec![]
                }
                .vector(4, size(value.len()), &[], value.as_bytes())
            );
        }
    }
    println!("{}", q.vector(1, size(words.len()), &words, &[]));
    println!("{}", q.vector(2, cp::needs_tier2_text(p) as u32, &[], &[]));
    diagnostic(&rows);
}

fn add(p: &mut Plan, typ: u8, bindings: &[(u16, &str)]) {
    let start = size(p.bindings.len());
    for &(id, s) in bindings {
        let offset = size(p.code.len());
        let idx = size(p.strings.len());
        p.strings.push(s.trim_start_matches('!'));
        if s.starts_with('!') {
            p.code.to_mut().extend([
                Opcode::Number as u8,
                2,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                Opcode::Bool as u8,
                1,
            ]);
        }
        p.code.to_mut().push(Opcode::Str as u8);
        p.code.to_mut().extend(idx.to_le_bytes());
        p.code.to_mut().push(Opcode::Return as u8);
        let expr = Code {
            offset,
            len: size(p.code.len()) - offset,
        };
        p.bindings.to_mut().push(BindingsRow {
            kind: if id >= 1000 {
                BindingKind::Prop
            } else {
                BindingKind::Style
            },
            id: id % 1000,
            expr,
            written: true,
        });
    }
    p.nodes.to_mut().push(NodesRow {
        node_type: typ,
        parent: None,
        arm: None,
        order: 0,
        handlers: Default::default(),
        surface: None,
        bindings: BindingsRange {
            start,
            len: size(bindings.len()),
        },
    });
}

fn tier2() {
    diagnostic(&[
        cp::Tier2Promotion {
            node: u32::MAX,
            property: "Ω",
            reason: "🦀",
        },
        cp::Tier2Promotion {
            node: 0,
            property: "",
            reason: "",
        },
    ]);
    let mut p = Plan::default();
    promotions(&p, BTreeSet::new());
    add(
        &mut p,
        1,
        &[
            (87, "anywhere"),
            (204, "balance"),
            (68, "!justify"),
            (92, ""),
            (93, ""),
            (94, ""),
        ],
    );
    add(
        &mut p,
        5,
        &[
            (87, "anywhere"),
            (204, "auto"),
            (68, "left"),
            (6, ""),
            (1092, ""),
            (87, "!anywhere"),
        ],
    );
    promotions(&p, BTreeSet::new());
    add(
        &mut p,
        0,
        &[(87, "normal"), (87, "!anywhere"), (204, "!auto")],
    );
    promotions(&p, BTreeSet::from([0, 2]));
    for (lo, hi) in [(5, 14), (42, 47)] {
        let mut p = Plan::default();
        let mut bindings: Vec<_> = (lo..=hi).map(|i| (i, "")).collect();
        bindings.push((31, "!inline"));
        add(&mut p, 0, &bindings);
        promotions(&p, BTreeSet::new());
    }
}
