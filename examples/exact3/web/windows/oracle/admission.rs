// Use the pinned accessors, range iterators and discriminants on both sides.
#![allow(dead_code)]
use exact_plan::{builder::PlanBuilder, ActionsId, BindingKind, BindingsRow, Code, EventKind};
mod original {
    include!(env!("ADMIT_REF"));
}
#[path = "adapter/reach.rs"]
mod adapter;

fn main() {
    let prop = |id| BindingsRow {
        kind: BindingKind::Prop,
        id,
        expr: Code::default(),
        written: true,
    };
    let wrong = BindingsRow {
        kind: BindingKind::Style,
        ..prop(37)
    };
    let press = (EventKind::Press, ActionsId(0), &[] as &[Code]);
    let end = (EventKind::Reachend, ActionsId(0), &[] as &[Code]);
    for kind in [4, 5, 3] {
        for events in [&[][..], &[press], &[end], &[end, press], &[press, end]] {
            for bindings in [
                &[][..],
                &[prop(36)],
                &[prop(37)],
                &[prop(38)],
                &[wrong],
                &[prop(37), wrong],
                &[wrong, prop(37)],
            ] {
                let mut b = PlanBuilder::new(0, 0);
                b.node(kind, None, None, 0, bindings, events, None);
                let plan = b.plan();
                let enabled = original::enabled(plan);
                let result = original::admit(plan, 0);
                assert_eq!(enabled, adapter::enabled(plan));
                assert_eq!(
                    result,
                    adapter::admit(plan, 0),
                    "{kind} {events:?} {bindings:?}"
                );
                let ev: Vec<_> = events.iter().map(|e| e.0 as u8).collect();
                let ids: Vec<_> = bindings
                    .iter()
                    .map(|b| ((b.kind as u32) << 16) | b.id as u32)
                    .collect();
                println!(
                    "{kind}\t{ev:?}\t{ids:?}\t{enabled}\t{}",
                    result.err().unwrap_or_else(|| "Ok(())".into())
                );
            }
        }
    }
    use adapter::EdgeMargin as M;
    assert!(adapter::pack(Some(M::default())).0 == 7);
    assert!(M::parse("1em").is_none());
    let large = format!("{}1pX 2%", " ".repeat(65535));
    assert!(M::parse(&large) == M::parse("1pX 2%"));
    if usize::BITS == 64 {
        // A zero-backed input with an immediately invalid leading byte.
        let wide = vec![0u8; 1usize << 32];
        assert!(M::parse(std::str::from_utf8(&wide).unwrap()).is_none());
    }
    let input = M::parse("0px 5%").unwrap();
    assert!(input.nonzero());
    let start = M::start_only(Some(input));
    assert!(start.uniform() == Some(input));
    assert!(M::start_only(None).uniform().is_none());
}
