use exact_layout::*;
use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn record(out: &mut String, name: &str, call: impl FnOnce() -> usize) {
    match catch_unwind(AssertUnwindSafe(call)) {
        Ok(n) => writeln!(out, "{name} len {n}"),
        Err(e) => {
            let msg = e
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap();
            writeln!(out, "{name} panic {msg}")
        }
    }
    .unwrap();
}

pub fn cases() -> String {
    let mut out = String::new();
    let item = LaneItemRecord {
        start_lane: 255,
        span: 16,
        stack_start: -3,
        outer_stack: 42,
    };
    let mut lanes = LaneItemList::default();
    lanes.push(item);
    let v = PlacedChild {
        offset: LayoutPoint {
            x: LayoutUnit::from_raw(-16),
            y: LayoutUnit::from_raw(255),
        },
        fragment: FragmentId(6699),
    };
    let children = ChildList::from(vec![v]);
    for x in [&lanes as &dyn std::fmt::Debug, &children] {
        writeln!(
            out,
            "{x:x?}\n{x:X?}\n{x:5?}\n{x:+?}\n{x:#010x?}\n{x:🦀^+11?}\n{x:*<7X?}\n{x:>85?}"
        )
        .unwrap();
    }
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let a = FragmentArena::default();
    let b = FragmentArena::default();
    let v = PlacedChild {
        fragment: a.insert(Fragment::default()),
        ..v
    };
    assert_eq!(v.fragment, b.insert(Fragment::default()));
    let children = ChildList::from(vec![v]);
    let mut held = ChildList::default();
    held.push(&a, v);
    held.push(&a, v);
    for (name, mut list) in [
        ("E27a", held.clone()),
        ("E27b", vec![v; 2].into()),
        ("E27c", (0..40).map(|_| v).collect()),
    ] {
        record(&mut out, name, || {
            list.push(&a, v);
            list.len()
        });
    }
    record(&mut out, "E27d", || {
        let mut list = ChildList::default();
        list.push(&a, v);
        list.push(&b, v);
        list.len()
    });
    for (name, mut list, i) in [
        ("E27e", children, 1),
        ("E27f", held, 3),
        ("E27g", vec![v; 2].into(), 4),
        ("E27h", vec![v; 33].into(), 40),
        ("missing", ChildList::default(), 0),
        ("wide", vec![v].into(), usize::MAX),
    ] {
        record(&mut out, name, || {
            list.replace(&a, i, v);
            list.len()
        });
    }
    for (name, n, i) in [("alias", 5, 32), ("tail", 5, 38), ("gone", 33, 64)] {
        let mut list = ChildList::from(vec![v; n]);
        record(&mut out, name, || {
            let mut changed = v;
            changed.offset.x = LayoutUnit::from_raw(7);
            list.replace(&a, i, changed);
            list[0].x.raw() as usize
        });
    }
    for (name, n, i) in [
        ("C81", 5, 5),
        ("C82", 3, 3),
        ("index empty", 0, 0),
        ("index full inline", 4, 4),
        ("index full chunk", 32, 32),
        ("index many", 33, 33),
        ("index wide", 3, usize::MAX),
    ] {
        let mut list = ChildList::from(vec![v; n]);
        if n > 0 {
            assert_eq!(list[n - 1], v.offset);
        }
        record(&mut out, name, || list[i].x.raw() as usize);
        record(&mut out, &format!("{name} mut"), || {
            list[i] = LayoutPoint::default();
            list.len()
        });
    }
    for (n, count) in [
        (33, 64),
        (40, 64),
        (70, 96),
        (5, 32),
        (70, 200),
        (5, usize::MAX),
        (3, 32),
        (0, 40),
        (3, 3),
        (3, 4),
        (40, 32),
        (70, 64),
        (70, 71),
        (33, 33),
        (33, 40),
        (5, 33),
    ] {
        let mut list = ChildList::default();
        for _ in 0..n {
            list.push(&a, v);
        }
        record(&mut out, &format!("prefix {n}/{count}"), || {
            let prefix = list.clone_prefix(&a, count);
            assert_eq!(prefix.iter().count(), n.min(count));
            assert!(prefix.get(n).is_none());
            prefix.len()
        });
    }
    record(&mut out, "lane", || {
        lanes.set(5, item);
        lanes.len()
    });
    #[cfg(lists_adapter)]
    {
        let mut probe = String::new();
        record(&mut probe, "published", || {
            lists_published_edit_is_refused_before_lending_the_view();
            1
        });
        assert_eq!(probe, "published panic a list written alone\n");
    }
    std::panic::set_hook(hook);
    out
}

mod churn;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("churn") {
        for n in [100_000, 200_000, 400_000, 800_000, 1_000_000] {
            churn::measure(n);
        }
    } else {
        print!("{}", cases());
    }
}
