use contract_syntax::{Expr, Node};
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Engine, Viewport};
use exact_session_verify::scene_checks as original;
use std::collections::BTreeSet;

mod k {
    include!(concat!(env!("VFY_BUILD"), "/scene_checks.rs"));
}

const CLEAN: &str = include_str!("fixtures/clean.contract");
const OCCLUDED: &str = include_str!("fixtures/occluded.contract");

fn snapshot(src: &str) -> exact_scene::Snapshot {
    let root = std::env::temp_dir().join(format!("vfy-scene-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("app.contract");
    std::fs::write(&path, src).unwrap();
    let compiled = Compiled::new(&path).unwrap();
    let mut engine = CoreEngine::compiled(&compiled, 1).unwrap();
    engine.open("/").unwrap();
    engine.resize(Viewport {
        width: 320.,
        height: 240.,
        font: 16.,
    });
    let rev = exact_scene::Producer::new(1, 1)
        .unwrap()
        .next(engine.walk().unwrap().unwrap())
        .unwrap()
        .unwrap();
    let mut snap = exact_scene::Snapshot::default();
    snap.apply(&rev).unwrap();
    std::fs::remove_dir_all(root).unwrap();
    snap
}

pub fn run() {
    assert_eq!(k::HOSTLESS_SCENE_SCOPE, original::HOSTLESS_SCENE_SCOPE);
    assert_eq!(exact_scene::flag::DISABLED, 16);
    let offset = |_: u32| (0., 0.);
    for src in [CLEAN, OCCLUDED] {
        let snap = snapshot(src);
        let expected = original::check_pointer_reachability(&snap, &offset);
        let got = k::check_pointer_reachability(&snap, &offset);
        assert_eq!(got.passed(), expected.passed());
        assert_eq!(got.scope, expected.scope);
        assert_eq!(got.checked_controls, expected.checked_controls);
        assert_eq!(got.occluded.len(), expected.occluded.len());
        for (a, b) in got.occluded.iter().zip(&expected.occluded) {
            assert_eq!(
                (a.node, a.bounds, &a.hits_observed),
                (b.node, b.bounds, &b.hits_observed)
            );
        }
        for node in snap.paint_order() {
            let item = snap.item(node).unwrap();
            let frame = snap.window_frame(node);
            let (x, y, w, h) = frame.unwrap_or_default();
            let occ = expected
                .occluded
                .iter()
                .find(|c| c.node == node)
                .map(|c| &c.hits_observed);
            let bits = [x.to_bits(), y.to_bits(), w.to_bits(), h.to_bits()];
            println!(
                "{}",
                serde_json::json!([
                    "node",
                    node,
                    item.node.flags,
                    snap.takes_input(node),
                    snap.inert(node),
                    snap.navigation_covered(node),
                    frame.is_some(),
                    bits,
                    occ,
                    expected.checked_controls
                ])
            );
        }
        for active in [None, Some(1), Some(2), Some(u32::MAX)] {
            for back in [None, Some(1), Some(2), Some(999999)] {
                let a = k::check_modal_focus_and_back(&snap, active, back);
                let b = original::check_modal_focus_and_back(&snap, active, back);
                assert_eq!(a.passed(), b.passed());
                assert_eq!(a.violations, b.violations);
                assert_eq!(a.scope, b.scope);
            }
        }
        for opaque in [BTreeSet::new(), BTreeSet::from(["/".into()])] {
            let a = k::check_covered_routes(&snap, &opaque);
            let b = original::check_covered_routes(&snap, &opaque);
            assert_eq!(a.passed(), b.passed());
            assert_eq!(a.violations, b.violations);
            assert_eq!(a.scope, b.scope);
        }
    }
    let base = snapshot(OCCLUDED);
    for modal in [false, true] {
        use exact_scene::{Authored, Entry, Role};
        let mut tables = base.tables();
        for (visit, node, outlet, url) in [(1u64, 2, 1, "/base"), (2, 4, 2, "/top")] {
            let e = Entry::new(visit, node, outlet, 0, 0, 0, 0, 0);
            tables.sides.entries.insert(visit, (e, url.into()));
        }
        if modal {
            tables.sides.roles.insert(
                4,
                (
                    Authored {
                        node: 4,
                        role: Role::Dialog as u32,
                        ..Default::default()
                    },
                    String::new(),
                ),
            );
        }
        let rev = exact_scene::Producer::new(1, 1)
            .unwrap()
            .next(tables)
            .unwrap()
            .unwrap();
        let mut snap = exact_scene::Snapshot::default();
        snap.apply(&rev).unwrap();
        let opaque = BTreeSet::from(["/base".into(), "/top".into()]);
        let a = k::check_covered_routes(&snap, &opaque);
        let b = original::check_covered_routes(&snap, &opaque);
        assert_eq!(a.violations, b.violations);
        assert!(!b.passed());
        let a = k::check_modal_focus_and_back(&snap, Some(2), Some(1));
        let b = original::check_modal_focus_and_back(&snap, Some(2), Some(1));
        assert_eq!(a.violations, b.violations);
        assert_eq!(!b.passed(), modal);
    }
    let file = contract_syntax::parse(CLEAN).unwrap();
    let mut expanded = contract_syntax::expand(&file).unwrap();
    let mut seed = 0x4a065eddu32;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let Node::Element { attrs, .. } = &expanded.root.view[0] else {
        unreachable!()
    };
    let template = attrs[0].clone();
    let names = [
        "testId",
        "overflow",
        "overflow-y",
        "overflow-x",
        "scroll",
        "onScroll",
        "scrollOffset",
        "scroll-timeline",
        "scroll-end",
        "scroll-End",
        "scroll\0",
        "",
        "overflow-xz",
    ];
    let values = [
        "auto", "scroll", "auto ", "", "A", "B", "☃", "scroll\n", "\0",
    ];
    let tags = ["list", "scroll", "column", "lists", "scroll\0", ""];
    let mut count = 0;
    for i in 0..1_000_000 {
        if i > 0 {
            let Node::Element {
                tag,
                attrs,
                children,
                ..
            } = &mut expanded.root.view[0]
            else {
                unreachable!()
            };
            children.clear();
            *tag = tags[pick(tags.len())].into();
            attrs.clear();
            for _ in 0..pick(9) {
                let mut attr = template.clone();
                attr.name = names[pick(names.len())].into();
                if pick(4) != 0 {
                    attr.value = Expr::Str(values[pick(values.len())].into(), attr.span);
                }
                attrs.push(attr);
            }
        }
        let a = k::check_quiet_scroll_advisory(&file, &expanded);
        let b = original::check_quiet_scroll_advisory(&file, &expanded);
        assert_eq!(a.len(), b.len(), "case {i}: {:?}", expanded.root.view);
        for (v, w) in a.iter().zip(&b) {
            assert_eq!(
                (&v.tag, &v.test_id, v.has_scroll_reader, &v.advisory),
                (&w.tag, &w.test_id, w.has_scroll_reader, &w.advisory),
                "case {i}: {:?}",
                expanded.root.view
            );
        }
        if i < 64 {
            let Node::Element { tag, attrs, .. } = &expanded.root.view[0] else {
                unreachable!()
            };
            let inputs: Vec<_> = attrs
                .iter()
                .map(|a| {
                    (
                        &a.name,
                        match &a.value {
                            Expr::Str(s, _) => Some(s),
                            _ => None,
                        },
                    )
                })
                .collect();
            let result = b
                .first()
                .map(|a| (&a.test_id, a.has_scroll_reader, &a.advisory));
            println!("{}", serde_json::json!(["scroll", tag, inputs, result]));
        }
        count += 1;
    }
    eprintln!("scroll {count}");
}

pub fn bench() {
    use std::hint::black_box;
    use std::time::Instant;
    for (name, input) in [("clean", CLEAN), ("occluded", OCCLUDED)] {
        let snap = snapshot(input);
        let offset = |_: u32| (0., 0.);
        let a = k::check_pointer_reachability(&snap, &offset);
        let b = original::check_pointer_reachability(&snap, &offset);
        assert_eq!(a.checked_controls, b.checked_controls);
        assert_eq!(a.occluded.len(), b.occluded.len());
        eprintln!("{name} inline_k={} inline_rust={} slots_k={} slots_rust={} hits_k={} hits_rust={} k_job_bytes={}",
            std::mem::size_of_val(&a),std::mem::size_of_val(&b),a.occluded.capacity(),b.occluded.capacity(),
            a.occluded.iter().map(|x|x.hits_observed.capacity()).sum::<usize>(),
            b.occluded.iter().map(|x|x.hits_observed.capacity()).sum::<usize>(),std::mem::size_of::<[u64;9]>());
        let measure = |laser: bool| {
            let start = Instant::now();
            if laser {
                for _ in 0..1024 {
                    black_box(k::check_pointer_reachability(black_box(&snap), &offset));
                }
            } else {
                for _ in 0..1024 {
                    black_box(original::check_pointer_reachability(
                        black_box(&snap),
                        &offset,
                    ));
                }
            }
            start.elapsed().as_nanos()
        };
        black_box((measure(true), measure(false)));
        for i in 0..21 {
            let a = measure(i % 2 == 1);
            let b = measure(i % 2 == 0);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            println!("{name} {r} {k} {}", measure(false));
        }
    }
}
