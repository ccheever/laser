use super::*;
use std::collections::BTreeMap as Map;
include!("decor_input.rs");
pub fn pack(rows: &mut Vec<u8>, id: exact_kernel_style::StyleId, value: &contract_syntax::Expr) {
    rows.push(id as u8);
    match value {
        contract_syntax::Expr::Str(s, _) => {
            rows.push(1);
            field(rows, s);
        }
        contract_syntax::Expr::Number(n, _) => {
            rows.push(2);
            rows.extend(n.to_le_bytes());
        }
        _ => unreachable!("K checked the literal before publication"),
    }
}

#[derive(Default)]
struct Context {
    decorations: Map<String, u32>,
    decoration_scopes: Map<u32, Vec<(String, String)>>,
}
impl Context {
    fn table(&self, attr: &Attr) -> Map<String, u32> {
        include!("decor_body.rs")
    }
}

pub fn run() {
    registry();
    let variants = ["", "unknown", "a", "b", "z\0é", "雪"];
    for n in 0..=4 {
        let mut cx = Context::default();
        for name in ["a", "b", "z\0é", "雪"].iter().take(n) {
            cx.decorations.insert(name.to_string(), 0);
        }
        for (i, index) in cx.decorations.values_mut().enumerate() {
            *index = i as u32;
        }
        for mode in 0..10 {
            cx.decoration_scopes.clear();
            if mode > 0 {
                let pairs = cx.decoration_scopes.entry(7).or_default();
                for i in 0..mode - 1 {
                    let alias = ["z", "é", "a", "z", "", "a", "z", "b"][i];
                    pairs.push((alias.into(), variants[(i + 2) % variants.len()].into()));
                }
            }
            if mode > 2 {
                cx.decoration_scopes
                    .insert(8, vec![("z".into(), "a".into()), ("啊".into(), "b".into())]);
            }
            for source in [0, 7, 8, u32::MAX] {
                let mut span = Span::default();
                span.source_id = source;
                let attr = Attr {
                    name: "decorations".into(),
                    value: Expr::None(span),
                    span,
                    written: true,
                };
                let table = cx.table(&attr);
                let (names, aliases, _) = inputs(cx.decorations.keys(), &cx.decoration_scopes);
                let mut input = vec![u8::from(!cx.decoration_scopes.is_empty())];
                input.extend(source.to_le_bytes());
                input.extend(aliases);
                let mut bytes = vec![];
                for (key, value) in &table {
                    field(&mut bytes, key);
                    bytes.extend(value.to_le_bytes());
                }
                println!(
                    "decor_table\t{}\t{}\t{}\t{}",
                    hex(&names),
                    hex(&input),
                    2 * table.len(),
                    hex(&bytes)
                );
            }
        }
    }
}

#[derive(Default)]
struct RegistryContext {
    decorations: Map<String, serde_json::Value>,
    decoration_scopes: Map<u32, Vec<(String, String)>>,
}
impl RegistryContext {
    fn table(&self, attr: &Attr) -> Map<String, serde_json::Value> {
        include!("decor_body.rs")
    }
}

fn registry() {
    use serde_json::json;
    for names in [
        &["z", "a", "m", "a", "m", "z"][..],
        &["a", "m", "z"],
        &["z", "m", "a"],
        &["雪", "", "é", "a", "é"],
        &[],
    ] {
        for mode in 0..=4 {
            let mut context = RegistryContext::default();
            let mut span = Span::default();
            span.source_id = 9;
            if mode != 0 {
                let pairs = context
                    .decoration_scopes
                    .entry(9 + u32::from(mode == 1))
                    .or_default();
                if mode != 2 {
                    for (key, target) in [
                        ("one", "z"),
                        ("two", "m"),
                        ("one", "a"),
                        ("a", "missing"),
                        ("\0", "雪"),
                        ("赤", "é"),
                        ("other", ""),
                        ("three", "a"),
                    ] {
                        pairs.push((key.to_string(), target.to_string()));
                    }
                }
                if mode == 4 {
                    context
                        .decoration_scopes
                        .insert(0, vec![("two".into(), "a".into())]);
                }
            }
            let mut declarations = vec![names.len() as u8];
            for (i, &name) in names.iter().enumerate() {
                let mut bytes = vec![];
                let mut values = vec![];
                if i != 2 {
                    let text = format!("{name} \"{i}\n🦊");
                    let id = StyleId::TextColor;
                    pack(&mut bytes, id, &Expr::Str(text.clone(), span));
                    values.push(json!([id as u16, text]));
                    let id = StyleId::TextShadow;
                    let number = i as f64 * -0.5;
                    pack(&mut bytes, id, &Expr::Number(number, span));
                    values.push(json!([id as u16, number]));
                }
                let previous = context.decorations.insert(name.to_string(), json!(values));
                declarations.push(6 + u8::from(previous.is_some()));
                field(&mut declarations, name);
                declarations.extend((bytes.len() as u32).to_le_bytes());
                declarations.extend(bytes);
            }
            let attr = Attr {
                name: "decorations".into(),
                value: Expr::None(span),
                span,
                written: true,
            };
            let table = context.table(&attr);
            let (_, aliases, _) = inputs(std::iter::empty(), &context.decoration_scopes);
            declarations.extend((context.decoration_scopes.len() as u32).to_le_bytes());
            declarations.extend(span.source_id.to_le_bytes());
            declarations.extend(aliases);
            let expected = json!(table).to_string();
            emit(
                "decor_registry",
                "",
                &declarations,
                expected.len() as u64,
                expected.as_bytes(),
            );
        }
    }
}
