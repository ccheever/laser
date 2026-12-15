use crate::{collections, TypeError};
use contract_syntax::{CollectionDecl, ServedFrom, Span};
mod reference {
    use super::*;
    include!("reference_calls.rs");
}
pub fn run() {
    let file=contract_syntax::parse("type R = {\n  id: string }\ncollection items: R key id origin\n  order (id)\ncomponent Items\n  view\n    text \"ok\"\n").unwrap();
    let mut rows = [file.collections()[0].clone(), file.collections()[0].clone()];
    let mut seed = 0x72d113a5u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut tested = 0;
    for i in 0..1_000_000u32 {
        let count = (next() % 3) as usize;
        let ch = char::from(i as u8).to_string();
        for r in &mut rows {
            r.name.clear();
            let parts = ["", "abc", "語", "\n", "\t", "$a", "`", "\u{0}", &ch];
            for _ in 0..next() % 12 {
                r.name.push_str(parts[next() as usize % parts.len()]);
            }
            if i % 65536 == 0 {
                r.name.push_str(&"x".repeat(65536));
            }
            r.span = Span::at(next(), 1, 4, next());
            r.served = (next() % 2 != 0).then(|| ServedFrom {
                source: "feed".into(),
                span: r.span,
                arguments: vec![],
            });
        }
        let r = &rows[0];
        assert_eq!(
            reference::window_error(&r.name, r.span),
            collections::window_error(&r.name, r.span),
            "window {i} {r:?}"
        );
        assert_eq!(
            reference::collection_count_error(rows[..count].iter()),
            collections::collection_count_error(rows[..count].iter()),
            "count {i} {rows:?}"
        );
        tested += 1;
    }
    println!("{tested}")
}
