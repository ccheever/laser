// Isolate the ordered indexes and projection. Both sides borrow the
// lowered objects by number and publish every selected row in key order.
mod page {
    include!(env!("PAGE_ABI"));
}
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::time::Instant;
fn rust(n: u32) -> Vec<u32> {
    let (mut bindings, mut handlers, mut slots) =
        (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for i in 0..n {
        let site = i * 73 % n;
        slots.insert(site, ("42".to_owned(), 1));
        bindings.insert((site, 0), (i, vec![site]));
        if site % 3 == 0 {
            handlers.insert((site, 1), (i, vec![site], vec![(site + 1) % n]));
        }
    }
    let written: BTreeSet<_> = handlers
        .values()
        .flat_map(|(_, w, _)| w.iter().copied())
        .collect();
    let mut reached = written.clone();
    let mut nodes = BTreeSet::new();
    let mut out = vec![];
    for ((site, prop), (id, reads)) in bindings {
        if reads.iter().any(|s| written.contains(s)) {
            nodes.insert(site);
            out.extend([site, prop, id]);
            reached.extend(reads);
        }
    }
    for ((site, id), (handle, _, deps)) in handlers {
        nodes.insert(site);
        reached.extend(deps);
        out.extend([site, id, handle]);
    }
    for (site, (text, id)) in slots {
        black_box(&text);
        if reached.contains(&site) {
            out.extend([site, 0, id]);
        }
    }
    for site in nodes {
        out.extend([site, 0, 0]);
    }
    out
}
fn laser(n: u32) -> Vec<u32> {
    let mut owner = page::host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    for i in 0..n {
        let site = i * 73 % n;
        assert!(owner.literal(0, 3, site, 1, b"42").unwrap());
        assert!(owner.binding(0, site, 0, i, false, &[site]).unwrap());
        if site % 3 == 0 {
            assert!(owner
                .handler(0, site, 1, 0, i, &[site], &[(site + 1) % n])
                .unwrap());
        }
    }
    assert_eq!(owner.project(0).unwrap(), 1);
    let mut out = vec![];
    let mut rows = vec![0; 3 * n as usize];
    for t in [1, 2, 3, 6] {
        let end = usize::try_from(owner.rows(0, t, &mut rows).unwrap()).unwrap();
        out.extend_from_slice(&rows[..end]);
    }
    out
}
fn main() {
    let side = std::env::args().nth(1).unwrap();
    let run = |f: fn(u32) -> Vec<u32>, n, reps| {
        let start = Instant::now();
        for _ in 0..reps {
            black_box(f(black_box(n)));
        }
        start.elapsed().as_nanos()
    };
    if side != "pair" {
        println!(
            "{}",
            run(if side == "rust" { rust } else { laser }, 2048, 3)
        );
        return;
    }
    for size in [1, 2, 3, 8, 127, 256, 1024, 2048] {
        assert_eq!(rust(size), laser(size));
    }
    for (n, reps) in [(8, 500), (256, 40), (1024, 3)] {
        for i in 0..11 {
            let (r, k) = if i % 2 == 0 {
                (run(rust, n, reps), run(laser, n, reps))
            } else {
                let k = run(laser, n, reps);
                (run(rust, n, reps), k)
            };
            println!("{n} {reps} {r} {k}");
        }
    }
}
