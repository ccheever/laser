use super::*;
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
mod contract {
    pub struct SourceMap;
}
mod projection {
    pub struct Request {
        pub html: String,
    }
    pub struct Page {
        pub activation: String,
        pub shape_data: String,
        pub has_inline_script: bool,
        pub request_head: Request,
        pub host_head: String,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reason {
    Refusal,
    Unproved { why: &'static str },
}
struct Plan {
    candidate: bool,
    called: Cell<bool>,
    requests: std::cell::RefCell<Vec<u32>>,
    answer: u32,
}
fn is_candidate(p: &Plan, _: &str) -> bool {
    p.candidate
}
fn prove(p: &Plan, _: &contract::SourceMap, _: &Path, url: &str, _: Option<()>) -> Proof {
    p.called.set(true);
    if url != "/" {
        p.requests.borrow_mut().push(url.parse().unwrap());
    }
    proof(p.answer).unwrap()
}
include!(env!("SETTLE_SOURCE"));
fn proof(id: u32) -> Option<Proof> {
    [
        Some(Proof::Static),
        Some(Proof::NotCandidate),
        Some(Proof::Refused(Reason::Refusal)),
        None,
    ][id as usize]
        .clone()
}
fn skip(r: &RouteRecord) -> u32 {
    match r.skip_why {
        None => 0,
        Some("route draws") => 1,
        Some("window mode") => 2,
        _ => unreachable!(),
    }
}
fn record(p: Option<Proof>, why: u32, fixed: bool, activation: bool, shape: bool) -> RouteRecord {
    RouteRecord {
        url: "/".into(),
        file: "file".into(),
        proof: p,
        skip_why: [None, Some("route draws"), Some("window mode")][why as usize],
        activation_script: activation,
        shape_script: shape,
        fixed_script: fixed,
    }
}
fn observe(
    r: RouteRecord,
    candidate: bool,
    tab: bool,
    stripped: bool,
    literal: bool,
    shell: bool,
) -> u32 {
    let mut split = SplitOutcome::default();
    if stripped {
        split.stripped.insert("file".into());
    }
    if shell {
        split.shells.push(("file".into(), "shell".into()));
    }
    let p = Plan {
        candidate,
        called: Cell::new(false),
        requests: Default::default(),
        answer: 0,
    };
    let tabs = if tab {
        BTreeSet::from(["file".into()])
    } else {
        BTreeSet::new()
    };
    let result = settle_reasons(
        &p,
        &contract::SourceMap,
        Path::new("."),
        vec![r],
        &split,
        &tabs,
        literal,
    );
    match result.values().next() {
        None => 0,
        Some(Reason::Refusal) => 1,
        Some(Reason::Unproved { why }) => match *why {
            "tab keys helper script" => 2,
            "document helper script" => 3,
            "route draws" => 4,
            "window mode" => 5,
            "scalar publisher kept script" => {
                assert!(p.called.get());
                6
            }
            _ => unreachable!(),
        },
    }
}
pub(super) fn exercise(counts: &mut Counts) {
    for i in 0..3 {
        check!(
            counts,
            web_pages_is_static(i),
            proof(i).unwrap().is_static()
        );
    }
    for mask in 0..1024 {
        let [a, b, c, d, e, f, g, h, _, z] = bits(mask);
        let host = if z { "<script src" } else { "script" };
        let page = projection::Page {
            activation: "x".repeat(d as usize),
            shape_data: "x".repeat(e as usize),
            has_inline_script: f,
            request_head: projection::Request {
                html: "x".repeat(g as usize),
            },
            host_head: host.into(),
        };
        let r = RouteRecord::new(
            "/".into(),
            "file".into(),
            a.then_some(Proof::Static),
            b,
            c,
            &page,
            h,
        );
        check!(
            counts,
            web_pages_record(a, b, c, d, e, f, g, h, host.as_bytes()),
            skip(&r)
                + 4 * r.activation_script as u32
                + 8 * r.shape_script as u32
                + 16 * r.fixed_script as u32
        );
        check!(
            counts,
            web_pages_split(a, b, c, d, e, f),
            observe(record(proof(2), 0, a, c, d), true, b, e, f, false) != 0
        );
        for why in 0..3 {
            let id = mask % 4;
            let result = if f && id == 0 {
                let fresh = observe(
                    record(None, 0, d, false, false),
                    c,
                    d && e,
                    false,
                    false,
                    false,
                );
                match fresh {
                    6 => 7,
                    x => x,
                }
            } else {
                observe(
                    record(proof(id), why, d, false, false),
                    c,
                    d && e,
                    false,
                    false,
                    false,
                )
            };
            check!(counts, web_pages_settle(id, why, c, d, e, f), result);
        }
    }
}

// Compare the complete published map and the ordered proof requests.
// Duplicates can arise in either the document or the shell namespace.
pub(super) fn batch(i: usize) {
    let mut x = (i as u32).wrapping_add(83771);
    let mut pick = |n: usize| {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        (x >> 16) as usize % n
    };
    let names = ["", "index.html", "x", "c", "🦀", "a", "é\n", "é"];
    let mut split = SplitOutcome::default();
    let mut tabs = BTreeSet::new();
    for name in names {
        if pick(4) == 1 {
            split.stripped.insert(name.into());
        }
        if pick(4) == 0 {
            tabs.insert(name.into());
        }
    }
    for _ in 0..pick(8) {
        split
            .shells
            .push((names[pick(8)].into(), names[pick(8)].into()));
    }
    let mut records = Vec::new();
    let mut facts = Vec::new();
    let plan = Plan {
        candidate: pick(5) != 0,
        called: Cell::new(false),
        requests: Default::default(),
        answer: pick(3) as u32,
    };
    let literal = pick(2) != 0;
    for j in 0..pick(12) {
        let id = pick(4) as u32;
        let why = if id == 3 { pick(3) as u32 } else { 0 };
        let mask = pick(8) as u32;
        let mut r = record(proof(id), why, mask & 4 != 0, mask & 1 != 0, mask & 2 != 0);
        r.file = names[pick(8)].into();
        r.url = j.to_string();
        facts.extend([why + 4 * mask, id, u32::from(plan.candidate)]);
        records.push(r);
    }
    let names = records
        .iter()
        .map(|r| r.file.clone())
        .chain(split.shells.iter().map(|p| p.1.clone()))
        .collect::<Vec<_>>();
    let (s, ends) = crate::width::keys(
        split
            .shells
            .iter()
            .map(|p| p.0.as_str())
            .chain(names.iter().map(String::as_str))
            .chain(split.stripped.iter().map(String::as_str))
            .chain(tabs.iter().map(String::as_str)),
    );
    let expected = settle_reasons(
        &plan,
        &contract::SourceMap,
        Path::new("."),
        records,
        &split,
        &tabs,
        literal,
    );
    let mut files = vec![0; names.len()];
    let mut owners = files.clone();
    let mut actions = files.clone();
    let mut requested = vec![];
    let n = loop {
        let n = crate::ffi::web_pages_resolve(
            &s,
            &ends,
            &facts,
            split.shells.len() as u32,
            split.stripped.len() as u32,
            literal,
            &mut files,
            &mut owners,
            &mut actions,
        )
        .unwrap();
        assert!(n >= 0, "case {i} {facts:?} {names:?}");
        if n <= u32::MAX as i64 {
            break n as usize;
        }
        assert!(requested.is_empty());
        for &j in &owners[..n as u32 as usize] {
            requested.push(j);
            facts[j as usize * 3 + 1] = 4 + plan.answer;
        }
    };
    assert_eq!(
        &requested,
        &*plan.requests.borrow(),
        "case {i} {facts:?} {names:?}"
    );
    let got = (0..n)
        .map(|j| {
            let reason = match actions[j] {
                1 => Reason::Refusal,
                x => Reason::Unproved {
                    why: match x {
                        2 => "tab keys helper script",
                        3 => "document helper script",
                        4 => "route draws",
                        5 => "window mode",
                        7 => "scalar publisher kept script",
                        _ => unreachable!(),
                    },
                },
            };
            (names[files[j] as usize].clone(), reason)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        got,
        expected.into_iter().collect::<Vec<_>>(),
        "case {i} {facts:?} {names:?}"
    );
}
