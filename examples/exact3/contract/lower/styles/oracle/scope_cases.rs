use super::*;
use std::collections::BTreeMap as Map;
include!("decor_input.rs");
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
