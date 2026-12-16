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
}
fn is_candidate(p: &Plan, _: &str) -> bool {
    p.candidate
}
fn prove(p: &Plan, _: &contract::SourceMap, _: &Path, _: &str, _: Option<()>) -> Proof {
    p.called.set(true);
    Proof::Static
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
