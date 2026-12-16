// Cross-check every decision named in F3. reference.rs below extracts
// the original leaf bodies. For the factored calls with no stand-alone
// Rust ABI, compare to independent models over the same immutable facts.
use crate::ffi as k;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
enum PropId {
    HeadTitle,
    HeadDescription,
    HeadStatus,
    Other,
}
struct Plan(bool);
mod census {
    pub struct Census {
        pub fragment: Option<()>,
    }
}
fn enabled(p: &Plan) -> bool {
    p.0
}
enum Proof {
    Static,
    NotCandidate,
    Refused,
}
include!(env!("DECISIONS"));

pub fn run() -> BTreeMap<&'static str, usize> {
    let mut counts = BTreeMap::new();
    macro_rules! check {
        ($entry:ident($($arg:expr),*),$wanted:expr) => {{
            let expected=$wanted;
            let actual=k::$entry($($arg),*).unwrap();
            let case=counts.entry(stringify!($entry)).or_insert(0);
            assert_eq!(actual,expected,"{} case {}",stringify!($entry),case);
            *case+=1;
        }}
    }
    for id in [
        PropId::HeadTitle,
        PropId::HeadDescription,
        PropId::HeadStatus,
        PropId::Other,
    ] {
        let code = match field(id) {
            Some("title") => 1,
            Some("description") => 2,
            Some("status") => 3,
            None => 0,
            _ => unreachable!(),
        };
        check!(web_pages_field(id as u32, 0, 1, 2), code);
    }
    for (i, p) in [Proof::Static, Proof::NotCandidate, Proof::Refused]
        .iter()
        .enumerate()
    {
        check!(web_pages_is_static(i as u32), p.is_static());
    }
    let mut dst = [0; 512];
    for i in [0, 1, 2, 9, 10, 999, u32::MAX as u64, u64::MAX] {
        let s = filename(i);
        check!(web_pages_file(i, &mut dst), s.len() as i64);
        assert_eq!(&dst[..s.len()], s.as_bytes());
        check!(web_pages_file(i, &mut dst[..s.len() - 1]), -1);
    }
    for count in [1, 2, 3, 11, u32::MAX] {
        for first in ["", "/a", "/文?x"] {
            for fix in [false, true] {
                let s = remedy(first, "home", count as usize, fix);
                check!(
                    web_pages_removed(first.as_bytes(), b"home", count, fix, &mut dst),
                    s.len() as i64
                );
                assert_eq!(&dst[..s.len()], s.as_bytes());
                check!(
                    web_pages_removed(
                        first.as_bytes(),
                        b"home",
                        count,
                        fix,
                        &mut dst[..s.len() - 1]
                    ),
                    -1
                );
            }
        }
    }
    for mask in 0..1024u32 {
        let bit = |i: u32| mask & (1 << i) != 0;
        let [a, b, c, d, e, f, g, h, j, z] = std::array::from_fn(|i| bit(i as u32));
        let flags: Vec<u8> = (0..8).map(|i| bit(i) as u8).collect();
        let concrete = flags.iter().filter(|&&x| x == 0).count() as u32;
        check!(web_pages_known(&flags), concrete);
        check!(web_pages_any(&flags), flags.contains(&1));
        let census = census::Census {
            fragment: b.then_some(()),
        };
        check!(
            web_pages_patch_end(a, b),
            !patch_end(&Plan(a), &census).is_empty()
        );
        let status = if !a {
            -2
        } else if !b && c {
            201
        } else {
            -1
        };
        check!(web_pages_statuses(a, b, c, 201), status);
        let owned = [0, j as u8];
        let ok = a && b && c && h && !(d || e || f || g || j);
        check!(web_pages_scalar(a, b, c, d, e, f, g, h, &owned), ok);
        check!(web_pages_arms(a, b, c, d, e), a && e && !(b || c || d));
        let content = match (a, b, c, d, e, f) {
            (_, true, ..) => 0,
            (true, _, false, ..) | (true, _, _, true, ..) => 1,
            (true, _, _, _, true, _) => 3,
            (false, _, _, true, true, true) => 0,
            (false, _, _, false, true, true) => 4,
            (false, _, _, _, false, true) => 5,
            _ => 2,
        };
        check!(web_pages_markup(a, b, c, d, e, f), content);
        let host = if z { "<script src" } else { "script" };
        let skip = if a {
            0
        } else if b {
            1
        } else if c {
            2
        } else {
            0
        };
        let record = skip
            + 4 * d as u32
            + 8 * e as u32
            + 16 * (f || g || h || host.contains("<script")) as u32;
        check!(
            web_pages_record(a, b, c, d, e, f, g, h, host.as_bytes()),
            record
        );
        check!(
            web_pages_split(a, b, c, d, e, f),
            scripted(a, b, c, d, e, f)
        );
        check!(
            web_pages_visible(a, b, c, d),
            if a || (b && c) { 2 } else { u32::from(!d) }
        );
        check!(
            web_pages_handler(a, b),
            match (a, b) {
                (true, _) => 1,
                (_, true) => 0,
                _ => 2,
            }
        );
        let proof = mask % 4;
        let reason = match (c && d, proof, skip, e, f) {
            (false, ..) | (_, 1, ..) => 0,
            (_, 2, ..) => 1,
            (_, 0, _, _, true) => 7,
            (_, 0, _, true, _) => 2,
            (_, 0, ..) => 3,
            (_, _, 1, ..) => 4,
            (_, _, 2, ..) => 5,
            _ => 6,
        };
        check!(web_pages_settle(proof, skip, c, d, e, f), reason);
        let changed = &flags[3..];
        let router = mask % 6;
        let effect = if a {
            -1
        } else if b {
            -2
        } else if c {
            -3
        } else {
            changed
                .iter()
                .enumerate()
                .find(|&(i, &x)| i != router as usize && x != 0)
                .map_or(0, |(i, _)| i as i64 + 1)
        };
        check!(web_pages_probe(a, b, c, changed, router), effect);
        let reads = [3, 1, 0, 2];
        let hit = reads
            .iter()
            .copied()
            .find(|&i| flags[i as usize] != 0)
            .map_or(-1, i64::from);
        check!(web_pages_affected(&reads, &flags), hit);
        let due = [5, 3, 3, 0];
        let timer = (0..4)
            .filter(|&i| flags[i] == 0 && flags[4 + i] != 0)
            .min_by_key(|&i| due[i])
            .map_or(-1, |i| i as i64);
        check!(web_pages_timer(&due, &flags[..4], &flags[4..]), timer);
        let groups = [&flags[0..3], &flags[3..5], &flags[5..]];
        let first = groups
            .iter()
            .position(|x| !x.contains(&0))
            .map_or(-1, |i| i as i64);
        check!(web_pages_pending(&[3, 5, 8], &flags), first);
        // A two-level ancestor path with two arms and an optional head.
        let nodes = [0, 1, 0, 1, 2, c as u32 + 2 * d as u32];
        let arms = [0, e as u32, 1, f as u32];
        check!(
            web_pages_query_free(a, b, &nodes, &arms),
            i32::from(!(a || b || c && (d || e || f)))
        );
        let mut active = BTreeSet::new();
        let mut edges = vec![];
        for i in 0..5 {
            if bit(i) {
                active.insert(i);
            }
            if bit(i + 5) {
                edges.extend([i, (i + 4) % 5]);
            }
        }
        let mut marks = flags[..5].to_vec();
        closure(&mut active, &edges);
        check!(web_pages_closure(&edges, &mut marks), true);
        for i in 0..5 {
            assert_eq!(marks[i], active.contains(&(i as u32)) as u8);
        }
        // Two actions and two slots. A write can wake a gated timer
        // which writes the other slot. A router read cannot wake it.
        let seeds = [0, a as u32];
        let edges = [2, 0, 3, 1];
        let timers = [1, b as u32 + 2 * c as u32, d as u32, 0, 1, e as u32, 1, 1];
        let slots = [f as u8 + 8 * g as u8, h as u8 + 8 * j as u8];
        let mut reached = BTreeSet::new();
        if !a {
            reached.insert(2);
        }
        loop {
            let prior = reached.len();
            closure(&mut reached, &edges);
            if b || d
                || (!g && (f || reached.contains(&0)))
                || (c && (e || (!j && (h || reached.contains(&1)))))
            {
                reached.insert(3);
            }
            if reached.len() == prior {
                break;
            }
        }
        let mut actual = [99; 4];
        check!(
            web_pages_written(&seeds, &edges, &timers, &[0, 1], &slots, &mut actual),
            true
        );
        for i in 0..4 {
            assert_eq!(actual[i], reached.contains(&(i as u32)) as u8);
        }
    }
    for limit in [0u64, 1, 512, 4096] {
        for count in [0, limit, limit + 1] {
            for on in [false, true] {
                let expected = if !on {
                    0
                } else if count <= limit {
                    1
                } else {
                    -1
                };
                check!(web_pages_populate(on, count, limit), expected);
            }
        }
    }
    for docs in 0..5 {
        for targets in 0..4 {
            let mut state = [0; 5];
            let mut visits = vec![];
            for doc in 0..docs {
                visits.push((1, doc, if doc == 0 { 0 } else { targets }));
                visits.extend((0..targets).map(|id| (2, doc, id)));
            }
            for (serial, (op, doc, id)) in visits.into_iter().enumerate() {
                check!(
                    web_pages_frontier(
                        &mut state,
                        serial as u32,
                        docs,
                        if serial == 0 { 0 } else { targets },
                        false
                    ),
                    op
                );
                assert_eq!((state[1], state[2]), (doc, id));
            }
            let serial = state[4];
            check!(
                web_pages_frontier(
                    &mut state,
                    serial,
                    docs,
                    if serial == 0 { 0 } else { targets },
                    false
                ),
                0
            );
            assert_eq!(state[1], docs);
        }
    }
    for (mut state, docs, targets) in [([1, 1, 0, 0, 1], 1, 1), ([2, 0, 1, 1, 2], 1, 1)] {
        let old = state;
        check!(
            web_pages_frontier(&mut state, old[4], docs, targets, false),
            -3
        );
        assert_eq!(old, state);
    }
    for owners in [vec![], vec![1], vec![0, 1, 0, 1], vec![0, 0]] {
        for count in 0..4 {
            let mut cursor = [0; 3];
            for (i, &on) in owners.iter().enumerate() {
                if on == 0 {
                    continue;
                }
                for step in 0..=count {
                    let [done, owner, id] = cursor;
                    let op = if step == 0 { 1 } else { 2 };
                    check!(
                        web_pages_navigate(&owners, count, done, owner, id, &mut cursor),
                        op
                    );
                    assert_eq!(cursor, [op as u32, i as u32, step.saturating_sub(1)]);
                }
            }
            let [done, owner, id] = cursor;
            check!(
                web_pages_navigate(&owners, count, done, owner, id, &mut cursor),
                0
            );
        }
    }
    counts
}

fn closure(active: &mut BTreeSet<u32>, edges: &[u32]) {
    let mut todo: Vec<_> = active.iter().copied().collect();
    while let Some(src) = todo.pop() {
        for pair in edges.chunks_exact(2) {
            if pair[0] == src && active.insert(pair[1]) {
                todo.push(pair[1]);
            }
        }
    }
}
