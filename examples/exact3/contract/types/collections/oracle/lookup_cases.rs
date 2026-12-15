use super::{
    lookup_input::{member, Loan},
    Collections,
};
use crate::{Shapes, StatusRef};
use contract_syntax::{CollectionOp, CollectionWrite, Expr, File, Span};
fn sample(s: &Shapes, name: &str, at: Span, component: &str) {
    let x = s.collections.as_ref().unwrap();
    let loan = Loan::new(x, 0, at);
    let mut data = loan.data.clone();
    let mut call = |mode: u32, key: &str, other: &str, code: u32| {
        data[0] = mode;
        crate::harvest::record("lookup", &data, &loan.pool, key, other, "", code, &[])
    };
    let pos = x.collection(name, at).map_or(0, |d| {
        1 + x
            .declarations
            .iter()
            .position(|v| std::ptr::eq(v, d))
            .unwrap() as u32
    });
    call(0, name, "", pos);
    let code = match x.status(name, at) {
        Some(StatusRef::Collection(site)) => loan.code(site) * 2,
        Some(StatusRef::Write(site)) => loan.code(site) * 2 + 1,
        None => 0,
        _ => unreachable!(),
    };
    call(1, name, "", code);
    call(
        2,
        name,
        component,
        x.foreign_result(component, name, at) as u32,
    );
    call(3, name, "", s.named_origin_add(at) as u32);
    let ident = Expr::Ident(name.into(), at);
    for obj in [ident.clone(), Expr::Str(name.into(), at)] {
        for field in ["id", "key"] {
            let e = Expr::Member(Box::new(obj.clone()), field.into(), at);
            let (mode, _, key, f) = member(&e);
            call(
                mode,
                key,
                f,
                s.write_id_site(&e).map_or(0, |v| loan.code(v)),
            )
        }
    }
    call(
        7,
        "",
        "",
        s.write_id_site(&ident).map_or(0, |v| loan.code(v)),
    );
}
pub(crate) fn visit(file: &File) {
    let Some(c) = file.components.first() else {
        return;
    };
    let mut x = Collections::default();
    x.declarations = file.collections().to_vec();
    x.component_spans.insert(c.name.clone(), c.span);
    x.owners.insert((c.span.source_id, c.span.line), c.span);
    for (&site, w) in file.names.collection_writes() {
        x.writes.insert(site, w.clone());
        if let Some((key, _)) = &w.result {
            x.results
                .entry(c.span)
                .or_default()
                .insert(key.clone(), site);
        }
    }
    let s = Shapes {
        collections: Some(Box::new(x)),
        ..Default::default()
    };
    if let Some(d) = file.collections().first() {
        sample(&s, &d.name, d.span, &c.name)
    }
    if let Some((&site, w)) = file.names.collection_writes().next() {
        let key = w.result.as_ref().map_or("none", |(n, _)| n.as_str());
        sample(&s, key, site, &c.name);
    }
}
pub(crate) fn extra() {
    let app = crate::harvest::origin();
    let original = app.collections()[0].clone();
    for i in 0..64 {
        let mut d = original.clone();
        let owner = Span::at(10, 1, 5, 0);
        let other = Span::at(40, 1, 5, 0);
        let site = Span::at(12, 1, 5, i % 2);
        if i % 3 == 0 {
            d.served = Some(contract_syntax::ServedFrom {
                source: "feed".into(),
                span: site,
                arguments: vec![],
            })
        }
        let key = if i % 5 == 0 { &d.name } else { "result" };
        let mut x = Collections::default();
        x.declarations.push(d.clone());
        x.owners
            .extend([((0, 10), owner), ((1, 10), owner), ((0, 40), other)]);
        x.component_spans.insert("App".into(), owner);
        let op = [
            CollectionOp::Add,
            CollectionOp::Put,
            CollectionOp::Set,
            CollectionOp::Remove,
        ][(i / 2 % 4) as usize];
        let result = (i % 7 != 0).then(|| (key.into(), site));
        if result.is_some() {
            x.results.entry(owner).or_default().insert(key.into(), site);
        }
        x.writes.insert(
            site,
            CollectionWrite {
                action: owner,
                target: d.name.clone(),
                target_span: if i % 4 == 0 { owner } else { site },
                op,
                op_span: site,
                result,
            },
        );
        let s = Shapes {
            collections: Some(Box::new(x)),
            ..Default::default()
        };
        sample(&s, key, site, "App");
        let span = Span::at(
            [9, 10, 11, 39, 40, 41][(i / 2 % 6) as usize],
            1,
            5,
            (i / 3) % 2,
        );
        sample(&s, key, span, if i % 4 == 0 { "Other" } else { "App" });
    }
}
