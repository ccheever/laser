use super::{
    register_input::{names, Loan},
    Collections,
};
use crate::{harvest::record, Shapes, Ty};
use contract_syntax::{File, Span};

fn probe(f: &File, member: bool) {
    let mut s = Shapes::default();
    for d in f.collections() {
        s.declared.insert(d.shape.clone());
        let fields = s.map.entry(d.shape.clone()).or_default();
        fields.push((d.key.clone(), Ty::String));
        fields.push((d.order.clone(), Ty::String));
        if let Some((name, _)) = &d.second_key {
            fields.push((name.clone(), Ty::String))
        }
    }
    let loan = Loan::new(f);
    let mut out = Vec::new();
    let code = match super::declare(f, &s) {
        Ok(None) => 0,
        Ok(Some(x)) => {
            for (at, i) in &loan.members {
                out.push(
                    (x.owners.get(&(at.source_id, at.line)) == Some(&f.components[*i].span)) as u8,
                )
            }
            for (site, w) in &loan.writes {
                let owner = if x.writes.contains_key(site) {
                    let c = f
                        .components
                        .iter()
                        .rposition(|c| c.actions.iter().any(|a| a.span == w.action))
                        .unwrap();
                    if let Some((name, _)) = &w.result {
                        assert_eq!(x.results[&f.components[c].span][name], **site);
                    }
                    1 + c as u32
                } else {
                    0
                };
                out.extend(owner.to_le_bytes())
            }
            for c in &f.components {
                assert_eq!(x.component_spans[&c.name], c.span);
                let (p, pool, _) = names(c, &x);
                record("member", &p, &pool, "", "", "", 0, &[]);
            }
            1 + (!x.results.is_empty()) as u32
        }
        Err(e)
            if e.id == "type-write-result-name"
                && e.message.contains("choose a distinct result name") =>
        {
            let i = loan
                .writes
                .iter()
                .position(|(_, w)| w.result.as_ref().is_some_and(|(_, s)| *s == e.span))
                .unwrap();
            out = e.message.into_bytes();
            3 + i as u32
        }
        Err(e) if member => {
            assert_eq!(e.id, "type-write-result-name");
            let mut x = Collections::default();
            let c = &f.components[0];
            for (&at, w) in f.names.collection_writes() {
                x.writes.insert(at, w.clone());
                let n = &w.result.as_ref().unwrap().0;
                x.results.entry(c.span).or_default().insert(n.clone(), at);
            }
            let (p, pool, sites) = names(c, &x);
            let id = sites.iter().position(|&s| s == e.span).unwrap();
            record(
                "member",
                &p,
                &pool,
                "",
                "",
                "",
                1 + id as u32,
                e.message.as_bytes(),
            );
            return;
        }
        Err(_) => return,
    };
    record("register", &loan.p, &loan.pool, "", "", "", code, &out)
}
pub(crate) fn visit(f: &File) {
    probe(f, false)
}
pub(crate) fn extra() {
    visit(&contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap());
    for n in ["alpha", "save", "saved", "beta"] {
        let src=format!("component Notes\n  action save\n    write saved = notes.remove(\"x\")\n    write {n} = notes.remove(\"y\")\n  view\n    text \"ok\"\n");
        let mut f = contract_syntax::parse(&src).unwrap();
        probe(&f, n == "save");
        f.components[0].actions[0].span = Span::at(224, 1, 4, 2);
        visit(&f);
    }
    let mut f=contract_syntax::parse("component Notes\n  action save\n    write saved = notes.remove(\"a\")\n  view\n    text \"ok\"\ncomponent Other\n  action save\n    write saved = notes.remove(\"a\")\n  view\n    text \"ok\"\n").unwrap();
    visit(&f);
    f.components.swap(0, 1);
    visit(&f);
    f.components[0].span = Span::at(530, 1, 3, 7);
    visit(&f);
}
