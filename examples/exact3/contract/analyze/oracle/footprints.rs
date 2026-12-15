use super::{ca::*, hex, Doc};
use contract_syntax::*;
use std::collections::BTreeSet;
fn s(v: &mut Vec<u8>, n: &str) {
    v.extend(n.bytes().map(|b| if b == 0 { 254 } else { b }));
    v.push(0)
}
fn names<'a>(v: &mut Vec<u8>, ns: impl IntoIterator<Item = &'a String>) {
    for n in ns {
        v.push(1);
        s(v, n)
    }
    v.push(0)
}
fn effect(v: &mut Vec<u8>, e: &EffectFootprint) {
    for ns in [
        &e.owned_slots,
        &e.read_shared,
        &e.write_shared,
        &e.sources,
        &e.mutations,
        &e.nav_verbs,
        &e.capabilities,
    ] {
        names(v, ns)
    }
    v.push(
        e.touches_focus as u8
            + 2 * e.touches_layout_visible as u8
            + 4 * e.arms_timer as u8
            + 8 * e.reads_clock as u8
            + 16 * e.uses_shared_queue as u8,
    )
}
fn action(v: &mut Vec<u8>, a: &ActionFootprint) {
    for (n, c) in &a.writes {
        v.push(1);
        s(v, n);
        for n in c {
            member(v, n)
        }
        v.push(0)
    }
    v.push(0);
    names(v, &a.nav_verbs);
    names(v, &a.capabilities);
    names(v, &a.unresolved);
    v.extend(u64::try_from(a.visited).unwrap().to_le_bytes())
}
pub fn table(f: &File, e: &Expanded) -> ProgramFootprints {
    let fp = compute_footprints(f, e);
    let mut v = vec![];
    for (n, a) in &fp.components {
        v.push(1);
        s(&mut v, n);
        effect(&mut v, a)
    }
    v.push(0);
    effect(&mut v, &fp.root);
    for (n, a) in &fp.actions {
        v.push(1);
        s(&mut v, n);
        action(&mut v, a)
    }
    v.push(0);
    action(&mut v, &fp.clock);
    println!("17:{}:{}", hex(&Doc::expanded(f, e).data), hex(&v));
    fp
}
pub fn cases() {
    let mut f=parse("component App\n  state n = 0\n  state m = 1\n  derive both = m + n\n  action go\n    if n == 0\n      n = push(m)\n    else\n      m = 4\n    focus(n)\n  view\n    text both\ncomponent Other\n  props\n    label: string\n  view\n    text label\n").unwrap();
    let mut e = expand(&f).unwrap();
    let mut fp = table(&f, &e);
    for a in fp.components.values() {
        println!(
            "21:{}:{:02x}",
            hex(&Doc::isolated(a).data),
            a.is_isolated() as u8
        )
    }
    let span = e.root.span;
    let ident = |name: &str| Expr::Ident(name.to_string(), span);
    let mut reads = vec![
        ident("both"),
        ident("n"),
        ident("m"),
        ident("absent"),
        Expr::Number(1., span),
    ];
    for name in ["n", "m", "both", "unknown"] {
        for body in ["n", "both", "unknown"] {
            reads.push(Expr::Let {
                name: name.into(),
                value: Box::new(ident("m")),
                body: Box::new(ident(body)),
                span,
            });
        }
    }
    for ex in reads {
        let mut v = vec![];
        names(&mut v, &expr_read_slots(&e.root, &ex));
        println!("18:{}:{}", hex(&Doc::read(&e.root, &ex).data), hex(&v));
    }
    for r in [vec![], vec!["n"], vec!["n", "m", "x"], vec!["n"]] {
        let reads: BTreeSet<_> = r.iter().map(|n| n.to_string()).collect();
        local(&fp, &reads);
        if reads.len() > 2 {
            fp.components.insert("Extra".into(), fp.root.clone());
        }
    }
    fp.clock.visited = usize::MAX;
    for k in [
        PropertyKind::Clock,
        PropertyKind::Always,
        PropertyKind::After("missing".into()),
        PropertyKind::After("go".into()),
        PropertyKind::After("cycle".into()),
    ] {
        fp.actions.entry("cycle".into()).or_default().unresolved = vec!["cycle".into()];
        for allow in [vec![], vec!["n".to_string(), "m".into()]] {
            frame(&fp, &k, &allow);
        }
    }
    f.components[0].actions[0].body.push(Stmt::Command {
        name: "go".into(),
        args: vec![],
        span: e.root.span,
    });
    e.root = f.components[0].clone();
    table(&f, &e);
}

pub fn local(fp: &ProgramFootprints, reads: &BTreeSet<String>) {
    let mut v = vec![];
    match check_locality(fp, reads) {
        Locality::ComponentLocal { component } => {
            v.push(1);
            s(&mut v, &component)
        }
        Locality::WholeProgram { reason } => {
            v.push(0);
            s(&mut v, &reason)
        }
    }
    println!("19:{}:{}", hex(&Doc::local(fp, reads).data), hex(&v));
}

fn member(v: &mut Vec<u8>, n: &str) {
    if n.is_empty() {
        v.push(253)
    }
    s(v, n)
}

pub fn frame(fp: &ProgramFootprints, k: &PropertyKind, allow: &[String]) {
    let mut v = vec![];
    match check_only_writes(fp, k, allow) {
        FrameVerdict::Checked { visited, writes } => {
            v.push(1);
            v.extend(u64::try_from(visited).unwrap().to_le_bytes());
            for n in writes {
                member(&mut v, &n)
            }
            v.push(0)
        }
        FrameVerdict::Unknown {
            offending_slot,
            call_chain,
            reason,
        } => {
            v.push(0);
            if let Some(slot) = offending_slot {
                member(&mut v, &slot)
            } else {
                v.push(0)
            }
            for n in call_chain {
                member(&mut v, &n)
            }
            v.push(0);
            s(&mut v, &reason)
        }
    }
    println!("20:{}:{}", hex(&Doc::frame(fp, k, allow).data), hex(&v))
}
