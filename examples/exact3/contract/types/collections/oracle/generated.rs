use super::{lookup_input, write_input, Collections};
use crate::{collections, err, infer, records, Scope, Shapes, Ty, TypeError};
use contract_syntax::{CollectionDecl, CollectionOp, CollectionWrite, Expr, ServedFrom, Span};
include!("count.rs");
include!("write.rs");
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
    let mut shapes = Shapes::default();
    shapes.declared.insert("R".into());
    shapes.map.insert(
        "R".into(),
        vec![("id".into(), Ty::String), ("value".into(), Ty::String)],
    );
    shapes.collections = Some(Box::new(Collections {
        declarations: file.collections().to_vec(),
        ..Default::default()
    }));
    let mut w = CollectionWrite {
        action: Span::point(6, 1),
        target: "items".into(),
        target_span: Span::point(7, 1),
        op: CollectionOp::Remove,
        op_span: Span::point(7, 7),
        result: None,
    };
    let scope = Scope::default();
    let shadow = |_| panic!("unexpected shadow");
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
            window_error(&r.name, r.span),
            collections::window_error(&r.name, r.span),
            "window {i} {r:?}"
        );
        assert_eq!(
            collection_count_error(rows[..count].iter()),
            collections::collection_count_error(rows[..count].iter()),
            "count {i} {rows:?}"
        );
        let at = Span::at(7, 16, 18, next() % 2);
        let name = match next() % 12 {
            0 => "items",
            1 => "R",
            2 => "failureMore",
            3 => "stack",
            4 => "sendMIDI",
            5 => "pending",
            6 => "failureMore\0",
            _ => r.name.as_str(),
        };
        let x = shapes.collections.as_deref().unwrap();
        let input = lookup_input::Loan::new(x, 0, at);
        let (code, _) = ask(
            k::ct_collections_lookup,
            &input.data,
            &input.pool,
            name,
            "",
            "",
        );
        assert_eq!(
            code,
            x.collection(name, at).is_some() as u32,
            "lookup {i} {name:?} {at:?}"
        );
        w.op = match next() % 4 {
            0 => CollectionOp::Add,
            1 => CollectionOp::Put,
            2 => CollectionOp::Set,
            _ => CollectionOp::Remove,
        };
        w.target_span = Span::at(7, 1, 6, (next() % 7 == 0) as u32);
        w.result = (next() % 3 != 0).then(|| (name.to_owned(), at));
        let key = Expr::Str(rows[1].name.clone(), Span::point(7, 32));
        let named = Expr::NamedArg("value".into(), Box::new(key.clone()), Span::point(7, 39));
        let args = match next() % 9 {
            0 => vec![],
            1 => vec![Expr::Bool(false, at)],
            2 => vec![named],
            3 => vec![key, named],
            4 => vec![Expr::Call("R".into(), vec![named], at)],
            5 => vec![Expr::Call(name.into(), vec![key], at)],
            6 => vec![key, Expr::Bool(true, at)],
            7 => vec![Expr::Call("R".into(), vec![key], at)],
            _ => vec![key],
        };
        let expected = collections::check_write(&w, &args, &scope, &shapes, at, shadow);
        let actual = check_write(&w, &args, &scope, &shapes, at, shadow);
        assert_eq!(actual, expected, "write {i} {w:?} {args:?}");
        tested += 1;
    }
    println!("{tested}")
}
