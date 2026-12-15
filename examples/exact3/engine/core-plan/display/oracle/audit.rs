use crate::{display_scope, k_scope, k_style, k_tier, style_selection as style, tier2};
use exact_plan::{
    BindingKind, BindingsId, BindingsRange, BindingsRow, Code, NodesId, NodesRow, Opcode, Plan,
};
use std::{
    cell::Cell,
    collections::BTreeSet,
    sync::atomic::{AtomicU32, Ordering::Relaxed},
};

static CALLS: [AtomicU32; 62] = [const { AtomicU32::new(0) }; 62];
pub fn called(op: u32) {
    CALLS[op as usize].fetch_add(1, Relaxed);
}
fn seen(op: usize) -> bool {
    CALLS[op].load(Relaxed) != 0
}

fn node(p: &mut Plan, kind: u8, parent: Option<u32>, start: u32, len: u32) {
    p.nodes.to_mut().push(NodesRow {
        node_type: kind,
        parent: parent.map(NodesId),
        arm: None,
        order: 0,
        handlers: Default::default(),
        surface: None,
        bindings: BindingsRange { start, len },
    });
}
fn binding(p: &mut Plan, id: u16, s: &str) {
    let offset = p.code.len() as u32;
    let idx = p.strings.len() as u32;
    p.strings.push(s);
    p.code.to_mut().push(Opcode::Str as u8);
    p.code.to_mut().extend(idx.to_le_bytes());
    p.code.to_mut().push(Opcode::Return as u8);
    p.bindings.to_mut().push(BindingsRow {
        kind: BindingKind::Style,
        id,
        expr: Code { offset, len: 6 },
        written: true,
    });
}
fn with_stacks() -> Plan {
    use exact_plan::{StackMemberKind::*, StackMembersRange, StackMembersRow, StacksRow};
    let mut p = Plan::default();
    for kind in [
        SystemUi,
        UiSansSerif,
        SansSerif,
        UiSerif,
        Serif,
        UiMonospace,
        Monospace,
        UiRounded,
    ] {
        let start = p.stack_members.len() as u32;
        p.stack_members.push(StackMembersRow { kind, family: None });
        p.stacks.push(StacksRow {
            members: StackMembersRange { start, len: 1 },
        });
    }
    p
}

// Harvest the private Rust guard and the validated repeated-display plans.
// The packets are replayed by the K-only builds as well as the adapter.
fn audit_edges() -> bool {
    use exact_plan::*;
    let mut vectors = Vec::new();
    for (first, second) in [
        ("inline", "block"),
        ("block", "inline"),
        ("block", "block"),
        ("inline", "inline"),
    ] {
        let mut p = with_stacks();
        binding(&mut p, 31, first);
        binding(&mut p, 31, second);
        binding(&mut p, 6, "1px");
        node(&mut p, 1, None, 0, 3);
        p.validate().unwrap();
        let skip = BTreeSet::new();
        let want = tier2::tier2_text_promotions(&p, &skip);
        let got = k_tier::tier2_text_promotions(&p, &skip);
        assert_eq!(
            want.len(),
            usize::from(first == "inline" || second == "inline")
        );
        let mut words = Vec::new();
        for r in &want {
            assert_eq!(
                (r.node, r.property, r.reason),
                (0, "padding_top", "non-atomic inline box edges")
            );
            words.extend([r.node, 6, 256]);
        }
        assert!(
            want.iter()
                .map(|r| (r.node, r.property, r.reason))
                .eq(got.iter().map(|r| (r.node, r.property, r.reason))),
            "display {first}, {second}"
        );
        let need = tier2::needs_tier2_text(&p);
        assert_eq!(need, k_tier::needs_tier2_text(&p));
        let q = Query::tier2(&p, &skip);
        vectors.push(q.vector(1, words.len() as u32, &words, &[]));
        vectors.push(q.vector(2, need as u32, &[], &[]));
    }

    // After depth parent transitions, fills A -> [B,D], B -> [C,D],
    // D -> [E] reach D twice at equal depth with different budgets.
    // The longer path visits depth+4 arms. The last legal visit is 257.
    for depth in [253u32, 254, 255] {
        let mut p = Plan::default();
        for i in 0..depth + 5 {
            p.arms.push(ArmsRow {
                region: RegionsId(i),
            });
            p.regions.push(RegionsRow {
                kind: RegionKind::Each,
                parent: None,
                arm: (i < depth).then_some(ArmsId(i + 1)),
                order: 0,
                subject: Default::default(),
                key: Default::default(),
                arms: ArmsRange { start: i, len: 1 },
            });
        }
        let [a, b, c, d, e] = [0, 1, 2, 3, 4].map(|i| ArmsId(depth + i));
        let fills = std::collections::BTreeMap::from([
            (a, vec![Some(b), Some(d)]),
            (b, vec![Some(c), Some(d)]),
            (d, vec![Some(e)]),
        ]);
        let start = Some(ArmsId(0));
        let op = Opcode::LoadItem;
        let want =
            display_scope::guard_payload::<true>(&p, Some(&fills), start, depth as usize, op);
        assert_eq!(want, depth == 253);
        assert_eq!(
            want,
            k_scope::guard_payload::<true>(&p, Some(&fills), start, depth as usize, op),
            "fill depth {depth}"
        );
        let mut q = Query::frames(&p, true, false);
        for (fill, callers) in fills {
            for caller in callers {
                q.a.extend([fill.0, 1, fill.0, caller.unwrap().0]);
                q.a[3] += 1;
            }
        }
        q.guard(start, depth, op as u32);
        vectors.push(q.vector(14, want as u32, &[], &[]));
    }
    std::fs::write("edges.tsv", vectors.join("\n") + "\n").unwrap();
    seen(1) && seen(2) && seen(14)
}

fn shared() -> bool {
    let mut p = with_stacks();
    binding(&mut p, 204, "balance");
    node(&mut p, 1, None, 0, 1);
    node(&mut p, 1, None, 0, 1);
    p.validate().unwrap();
    let mut ok = true;
    for skip in [
        BTreeSet::new(),
        BTreeSet::from([0]),
        BTreeSet::from([1]),
        BTreeSet::from([0, 1]),
    ] {
        let want = tier2::tier2_text_promotions(&p, &skip);
        let got = k_tier::tier2_text_promotions(&p, &skip);
        ok &= want
            .iter()
            .map(|r| (r.node, r.property, r.reason))
            .eq(got.iter().map(|r| (r.node, r.property, r.reason)));
    }
    ok && seen(1) && seen(4)
}
fn caption() -> bool {
    use exact_core::style_ir::{StylePropId as P, StyleValue as V};
    let literal = crate::translate::Binding::Style(P::TEXT_ALIGN, V::Keyword(2));
    let mut ok = true;
    for (parent, button) in [
        (None, u32::MAX),
        (Some(u32::MAX), u32::MAX),
        (None, 0),
        (Some(0), 0),
        (Some(1), 0),
    ] {
        let mut p = Plan::default();
        binding(&mut p, 68, "center");
        node(&mut p, 1, parent, 0, 1);
        let calls = Cell::new(0);
        let read = |_| {
            calls.set(calls.get() + 1);
            Some(&literal)
        };
        let want = style::centered_caption(&p, button as usize, 0, read);
        let expected = (want, calls.replace(0));
        let got = k_style::centered_caption(&p, button as usize, 0, read);
        if expected != (got, calls.get()) {
            eprintln!(
                "parent {parent:?} button {button} expected {expected:?} got {:?}",
                (got, calls.get())
            );
            ok = false;
        }
    }
    ok && seen(40) && seen(57)
}
fn unread() -> bool {
    let mut p = Plan::default();
    let mut ok = true;
    for id in [1, 174, 203, 252, 253] {
        binding(&mut p, id, "none");
        ok &= style::unread_rows(&p) == k_style::unread_rows(&p);
    }
    ok && seen(32)
}
fn arm_plan(kind: exact_plan::RegionKind) -> Plan {
    use exact_plan::*;
    let mut p = Plan::default();
    p.arms.push(ArmsRow {
        region: RegionsId(0),
    });
    p.regions.push(RegionsRow {
        kind,
        parent: None,
        arm: None,
        order: 0,
        subject: Default::default(),
        key: Default::default(),
        arms: ArmsRange { start: 0, len: 1 },
    });
    p
}

fn mixed() -> bool {
    use exact_plan::*;
    let mut p = arm_plan(RegionKind::When);
    binding(&mut p, 31, "block");
    node(&mut p, 0, None, 0, 1);
    p.component_defs.push(ComponentDefsRow {
        arm: ArmsId(0),
        name: StrId(0),
        props: DerivesRange { start: 0, len: 0 },
    });
    let n = p.node(NodesId(0));
    let b = p.binding(BindingsId(0));
    let mut ok = true;
    for first in [false, true] {
        let mut r = display_scope::DisplayScope {
            plan: &p,
            order: &[],
            inputs: None,
        };
        let mut k = k_scope::DisplayScope {
            plan: &p,
            order: &[],
            inputs: None,
        };
        for mode in [first, !first, !first, first] {
            let (want, got) = if mode {
                (
                    display_scope::display_in_scope::<true>(&mut r, &n, &b),
                    k_scope::display_in_scope::<true>(&mut k, &n, &b),
                )
            } else {
                (
                    display_scope::display_in_scope::<false>(&mut r, &n, &b),
                    k_scope::display_in_scope::<false>(&mut k, &n, &b),
                )
            };
            if got != want || want != mode {
                eprintln!("first {first} mode {mode} expected {want} got {got}");
                ok = false;
            }
        }
    }
    ok
}

fn scope<const COMPONENTS: bool>() -> bool {
    let mut p = Plan::default();
    binding(&mut p, 31, "block");
    binding(&mut p, 31, "none");
    p.code.to_mut()[6] = Opcode::LoadParam as u8;
    p.code.to_mut()[7] = 0;
    p.code.to_mut()[9] = Opcode::Return as u8;
    p.bindings.to_mut()[1].expr.len = 4;
    node(&mut p, 0, None, 0, 2);
    let n = p.node(NodesId(0));
    let mut ok = true;
    for first in 0..2 {
        let mut r = display_scope::DisplayScope {
            plan: &p,
            order: &[],
            inputs: None,
        };
        let mut k = k_scope::DisplayScope {
            plan: &p,
            order: &[],
            inputs: None,
        };
        for id in [first, 1 - first, first] {
            let b = p.binding(BindingsId(id));
            let want = display_scope::display_in_scope::<COMPONENTS>(&mut r, &n, &b);
            let got = k_scope::display_in_scope::<COMPONENTS>(&mut k, &n, &b);
            ok &= want == got && want == (id == 0);
        }
    }
    ok && seen(10) && seen(11)
}
include!("grammar.rs");
include!("entries.rs");

pub fn probe() {
    let mode = std::env::args().nth(1).unwrap();
    let ok = match mode.as_str() {
        "grammar" => return grammar(),
        "depth" => depth(),
        "edges" => audit_edges(),
        "mixed" => mixed(),
        "shared" => shared(),
        "caption" => caption(),
        "unread" => unread(),
        "scope" => scope::<true>() & scope::<false>(),
        "entry" | "skip" | "reply" => {
            CHANGE.store(mode == "reply", Relaxed);
            let name = std::env::args().nth(2).unwrap();
            if mode == "skip" {
                SKIP.set(name.clone()).unwrap();
            }
            let passed = entry(&name);
            assert_eq!(INJECTED.load(Relaxed), mode != "entry", "control {name}");
            passed
        }
        _ => panic!("unknown probe"),
    };
    println!("{}/1 passed", u8::from(ok));
    std::process::exit(i32::from(!ok));
}
