use super::*;
use contract_types::strings::Strings;
use exact_plan::{Opcode, Stdlib};
use std::collections::{BTreeMap, BTreeSet};

pub struct Sites {
    pub translations: Option<BTreeSet<Span>>,
}

pub fn job<'a>(ty: &'a Ty, types: &'a contract_types::Types) -> Lowerer<'a> {
    Lowerer {
        inferred: ty,
        observed: vec![],
        types,
        b: exact_plan::builder::PlanBuilder::new(0, 0),
        locale: None,
        format: None,
        sets_locale: false,
        texts_used: BTreeSet::new(),
        sites: None,
    }
}
pub fn shape(base: &str, names: &[&str]) -> contract_types::Types {
    let mut types = contract_types::Types::default();
    if !names.is_empty() {
        let tables = names
            .iter()
            .map(|&name| {
                let mut rows = BTreeMap::new();
                for key in ["a", "b", "z", "é"] {
                    if name != base && key == "b" {
                        continue;
                    }
                    rows.insert(key.to_string(), format!("{name}.{key}"));
                }
                (name.to_string(), rows)
            })
            .collect();
        types.shapes.strings = Some(
            Strings {
                base: base.into(),
                tables,
            }
            .into(),
        );
    }
    types
}
fn text(present: bool, existing: bool, site: bool, kinds: &[u8]) {
    let types = if present {
        shape("en", &["en"])
    } else {
        shape("", &[])
    };
    let mut l = job(&Ty::String, &types);
    if existing {
        l.locale = Some(exact_plan::SlotsId(0));
    }
    if site {
        l.sites = Some(Sites {
            translations: Some(BTreeSet::new()),
        });
    }
    let args: Vec<_> = kinds
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let at = Span::point(i as u32, 1);
            match k {
                b'k' => Expr::Str("a".into(), at),
                b's' | b'n' => Expr::NamedArg(
                    format!("arg{i}"),
                    Box::new(if *k == b's' {
                        Expr::Str("x".into(), at)
                    } else {
                        Expr::Number(1.0, at)
                    }),
                    at,
                ),
                _ => Expr::None(at),
            }
        })
        .collect();
    let mut asm = Asm::new();
    let r = l.text_call(
        &mut asm,
        &args,
        Span::point(0, 1),
        &Scope::default(),
        &mut 0,
    );
    let mut ops = vec![];
    if !l.b.plan().slots.is_empty() {
        ops.push(1);
    }
    if l.texts_used.contains("a") {
        ops.push(2);
    }
    let bytes = asm.finish();
    let mut i = 0;
    let mut names = 0;
    while i < bytes.len() {
        let op = bytes[i];
        i += 1;
        if op == Opcode::Return as u8 {
            break;
        }
        if op == Opcode::Call as u8 {
            let code = bytes[i];
            i += 1;
            if code == Stdlib::ToString as u8 {
                ops.push(7)
            } else {
                assert_eq!(code, Stdlib::T as u8);
                ops.push(9)
            }
        } else if op == Opcode::Number as u8 {
            ops.push(6);
            i += 8;
        } else {
            let value = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
            i += 4;
            if op == Opcode::Str as u8 {
                let s = &l.b.plan().strings[value as usize];
                if names == 0 {
                    assert_eq!(s, "a");
                    ops.push(4)
                } else {
                    assert_eq!(s, &format!("arg{names}"));
                    ops.push(5)
                }
                names += 1;
            } else if op == Opcode::LoadSlot as u8 {
                assert_eq!(l.locale.unwrap().0, value);
                ops.push(3);
            } else {
                assert_eq!(op, Opcode::List as u8);
                ops.extend([8, value as u8]);
            }
        }
    }
    if site
        && !l
            .sites
            .as_ref()
            .unwrap()
            .translations
            .as_ref()
            .unwrap()
            .is_empty()
    {
        ops.push(10);
    }
    match &r {
        Ok(Ty::String) => ops.push(11),
        Err(e) => ops.push(if e.span.line == 0 { 12 } else { 13 }),
        _ => unreachable!(),
    };
    println!(
        "text\tcl_locales_test_text(present: {present}, existing: {existing}, sites: {site}, args: {}, ops: {}, {})",
        lit(kinds),
        lit(ops),
        diag(r.map(drop))
    );
}
pub fn run() {
    for k in ["", "?", "k", "ks", "kn", "ksns", "k?", "kn?", "kk"] {
        for site in [true, false] {
            text(true, false, site, k.as_bytes());
        }
    }
    text(true, true, true, b"kns");
    text(false, false, true, b"k");
    for (base, tags) in [
        ("", vec![]),
        ("en", vec!["en"]),
        ("en-US", vec!["en-US"]),
        ("ar", vec!["ar"]),
        ("en", vec!["en", "xx"]),
        ("fr", vec!["ar", "en", "fr"]),
        ("ar", vec!["ar", "fr", "he"]),
    ] {
        let types = shape(base, &tags);
        let mut ends = vec![];
        let mut data = String::new();
        for t in tags {
            data.push_str(t);
            ends.extend((data.len() as u32).to_le_bytes());
        }
        for state in 0..3 {
            let mut l = job(&Ty::Number, &types);
            l.format = match state {
                1 => Some(None),
                2 => Some(Some(exact_plan::SlotsId(0))),
                _ => None,
            };
            let mut asm = Asm::new();
            l.push_format_locale(&mut asm).unwrap();
            let byte = asm.finish()[0];
            let mut op = if byte == Opcode::LoadSlot as u8 {
                2
            } else {
                assert_eq!(byte, Opcode::Str as u8);
                1
            };
            if state == 0 {
                op += 2;
            }
            println!(
                "push\tcl_locales_test_push(state: {state}, tags: {}, ends: {}, expected: {op})",
                lit(&data),
                lit(&ends)
            );
        }
        for (locale, sets, format) in [
            (false, false, 0),
            (true, false, 0),
            (false, true, 0),
            (false, false, 1),
            (false, false, 2),
        ] {
            let mut l = job(&Ty::String, &types);
            if locale {
                l.locale = Some(exact_plan::SlotsId(0));
            }
            l.sets_locale = sets;
            l.format = match format {
                1 => Some(None),
                2 => Some(Some(exact_plan::SlotsId(0))),
                _ => None,
            };
            l.texts_used = ["b", "x", "z", "é"].map(String::from).into();
            l.bake_texts().unwrap();
            let plan = l.b.plan();
            let flags = (!plan.slots.is_empty() as u32)
                + 2 * (plan.locale.is_some() as u32)
                + 4 * (plan.format.is_some() as u32);
            let mut order = vec![];
            for row in &plan.locales {
                let name = plan.str(row.name);
                let tables = &types.shapes.strings.as_ref().unwrap().tables;
                order.push(tables.keys().position(|k| k == name).unwrap() as u8);
                order.push(row.rtl as u8);
                if format == 0 {
                    let mut keys = vec![];
                    let mut used = vec![];
                    for key in tables[name].keys() {
                        projection::row(&mut keys, key, 0, &[]);
                    }
                    for key in &l.texts_used {
                        projection::row(&mut used, key, 0, &[]);
                    }
                    let mut indices = vec![];
                    for i in row.texts.start..row.texts.start + row.texts.len {
                        let text = &plan.texts[i as usize];
                        let key = plan.str(text.key);
                        assert_eq!(plan.str(text.text), tables[name][key]);
                        indices.push(tables[name].keys().position(|k| k == key).unwrap() as u8);
                    }
                    println!(
                        "texts\tcl_locales_test_keys(used: {}, keys: {}, expected: {})",
                        lit(used),
                        lit(keys),
                        lit(indices)
                    );
                }
            }
            let present = types.shapes.strings.is_some();
            println!(
                "bake\tcl_locales_test_bake(present: {present}, base: {}, tags: {}, ends: {}, locale: {locale}, format: {format}, sets: {sets}, flags: {flags}, expected: {})",
                lit(base),
                lit(&data),
                lit(&ends),
                lit(order)
            );
        }
    }
}
