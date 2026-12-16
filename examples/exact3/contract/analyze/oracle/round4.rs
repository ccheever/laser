use super::{ca::*, emit, footprints, Doc};
use contract_syntax::*;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub fn shown() {
    for event in ["press", "navigate"] {
        for name in ["go", "g\0o", "g#o\u{301}", "g\0#hidden", "g#\0hidden"] {
            let mut file = parse(&format!("component App\n  state n = 1\n  action go(x: number, y: number, z: number)\n    n = 2\n  view\n    button \"go\" {event}=go\n")).unwrap();
            let good = parse("component App\n  state n = 1\n  action go(x: number, y: number, z: number)\n    n = 2\n  view\n    text n\n").unwrap();
            let ck = contract_types::check(&good, |_| false).unwrap();
            let mut expanded = ck.expanded;
            let c = &mut file.components[0];
            c.actions[0].name = name.into();
            let Node::Element { attrs, .. } = &mut c.view[0] else {
                unreachable!()
            };
            let Expr::Ident(id, _) = &mut attrs[0].value else {
                unreachable!()
            };
            *id = name.into();
            expanded.root = c.clone();
            let ck = contract_types::Checked {
                file: &file,
                types: ck.types,
                expanded,
            };
            let d = Doc::checked(&ck);
            let errors = check_all(&ck).unwrap_err();
            assert!(
                errors[0]
                    .message
                    .contains(&format!("{event}={}", name.split('#').next().unwrap())),
                "{event}: {errors:?}"
            );
            assert!(!errors[0].message.contains("hidden"));
            emit(7, &d, errors);
            emit(8, &d, vec![check(&ck).unwrap_err()]);
        }
    }
}

pub fn sets() {
    let mut fp = ProgramFootprints::default();
    let names = ["", "a", "a\0", "a\0b", "a0", "ab", "z", "é", "😀"];
    let slots: Vec<String> = names.iter().map(|s| s.to_string()).collect();
    let all: BTreeSet<_> = slots.iter().cloned().collect();
    fp.clock.visited = usize::MAX;
    fp.clock.writes = all
        .iter()
        .map(|s| (s.clone(), vec!["a\0".into(), "".into(), s.clone()]))
        .collect();
    fp.components.entry("A".into()).or_default().owned_slots = all.clone();
    footprints::local(&fp, &all);
    for end in 0..=slots.len() {
        let mut allowed = slots[..end].to_vec();
        allowed.reverse();
        allowed.extend(["🦀".into(), "ax".into(), "ax".into()]);
        footprints::frame(&fp, &PropertyKind::Clock, &allowed);
        let reads = slots[end..].iter().cloned().collect();
        footprints::local(&fp, &reads);
    }
    for slot in &slots {
        let mut subset = all.clone();
        subset.remove(slot);
        let mut allow: Vec<_> = subset.iter().cloned().collect();
        allow.rotate_right(3);
        footprints::frame(&fp, &PropertyKind::Clock, &allow);
        footprints::local(&fp, &subset);
        fp.components.get_mut("A").unwrap().owned_slots = subset;
        footprints::local(&fp, &all);
        fp.components.get_mut("A").unwrap().owned_slots = all.clone();
    }
    // Equal cardinality cannot establish subset. Vary one key inside,
    // below and above the owned range without changing the set length.
    for reads in [["a", "a0"], ["a", "aa"], ["0", "a"], ["a", "z"]] {
        fp.components.get_mut("A").unwrap().owned_slots = BTreeSet::from(["a".into(), "a0".into()]);
        footprints::local(&fp, &BTreeSet::from(reads.map(String::from)));
    }
    fp.components.get_mut("A").unwrap().owned_slots = all.clone();
    fp.clock.writes.clear();
    footprints::frame(&fp, &PropertyKind::Clock, &slots);
    fp.clock.writes = BTreeMap::from([("a".into(), vec![])]);
    for name in ["", "a", "a\0"] {
        footprints::frame(&fp, &PropertyKind::Clock, &[name.into()]);
    }
    fp.components.insert("B".into(), fp.components["A"].clone());
    footprints::local(&fp, &all);
    fp.components
        .get_mut("A")
        .unwrap()
        .read_shared
        .insert("external".into());
    footprints::local(&fp, &all);
}

// Check the entire verdict, including every key, outside the timed region.
pub fn scale() {
    for n in [10_000, 20_000, 40_000] {
        let mut fp = ProgramFootprints::default();
        let allowed: Vec<_> = (0..n).rev().map(|i| format!("slot{i:05}")).collect();
        let slots: BTreeSet<_> = allowed.iter().cloned().collect();
        fp.components.entry("Only".into()).or_default().owned_slots = slots.clone();
        fp.clock.writes = slots.iter().map(|s| (s.clone(), vec![])).collect();
        fp.clock.visited = n;
        let start = Instant::now();
        let frame = check_only_writes(&fp, &PropertyKind::Clock, &allowed);
        let elapsed = start.elapsed();
        let FrameVerdict::Checked { writes, visited } = frame else {
            panic!("frame {n}")
        };
        assert_eq!(visited, n);
        assert_eq!(writes, slots);
        let start = Instant::now();
        let local = check_locality(&fp, &slots);
        let locality = start.elapsed();
        assert!(matches!(local, Locality::ComponentLocal { component } if component=="Only"));
        println!("{n} slots: both checked");
        eprintln!("SCALE {n} {} {}", elapsed.as_micros(), locality.as_micros());
    }
}

pub fn scope() {
    for (prefix, arg) in [
        ("", "pick(pair).b"),
        ("", "pick(pair).a"),
        ("", "(flag ? pair : other).a"),
        ("let x = pair\n      ", "x.a"),
        ("let x = pair\n      let y = x\n      ", "y.b"),
        ("let x = pair.a\n      ", "x"),
        ("let x = 7\n      ", "x"),
        ("let x = \"yes\"\n      ", "x"),
        ("let x = true\n      ", "x"),
        ("let x = [1, 2]\n      ", "x"),
        ("let x = flag ? 1 : 2\n      ", "x"),
        ("let x = 1 + 2\n      ", "x"),
        ("let x = some(1)\n      ", "x"),
        ("let x = [some(1)]\n      let y = x\n      ", "y"),
        ("let x = [1, 2]\n      ", "[x]"),
        ("let x = [1, 2]\n      let y = some(x)\n      ", "y"),
    ] {
        let source = format!("type Pair = {{ a: number, b: string }}\nfn pick(p: Pair) -> Pair = p\ncomponent App:\n  state pair = Pair(a=1, b=\"ok\")\n  state other = Pair(a=2, b=\"yes\")\n  state flag = true\n  action go:\n    flag = false\n  view:\n    column:\n      {prefix}button \"go\" press=go({arg})\n");
        let f = parse(&source).unwrap_or_else(|e| panic!("{source} {e:?}"));
        let ck = contract_types::check(&f, |_| false).unwrap_or_else(|e| panic!("{source} {e:?}"));
        let errors = check_all(&ck).unwrap_err();
        assert!(!errors[0].message.contains("<type>"), "{source} {errors:?}");
        let d = Doc::checked(&ck);
        emit(7, &d, errors);
        emit(8, &d, vec![check(&ck).unwrap_err()]);
    }
}
