//! Differential check of oracle_turns/sensitive.lsrk and kept.lsrk against
//! web/tests/support/routes.rs `sensitive`, `visit_frame` and
//! `kept_controls`, on plans the unmodified contract compiler builds.
//! check.py cuts routes.rs from `type KeptRow` to the end of
//! `kept_controls` verbatim into the marked line below; the plan tables come from
//! shared/adapter/plan_view.rs. It also asserts routes.rs's
//! tabs_own_editors_follow_plan_eligibility counts on the K. Exits 1 at
//! the first disagreement and prints the case.
#![allow(dead_code)]
use exact_kernel_style::{NodeType, PropId};
use exact_plan::{
    bytecode::instructions, BindingKind, Code, EventKind, NodesId, NodesRow, Opcode, Plan,
    RegionKind, RegionsId, Stdlib, StrId,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[path = "@SHARED@/adapter/plan_view.rs"]
mod plan_view;
#[allow(dead_code, non_camel_case_types, unused_imports, clippy::all)]
mod ks {
    include!("@ABI@/sensitive.rs");
}
#[allow(dead_code, non_camel_case_types, unused_imports, clippy::all)]
mod kk {
    include!("@ABI@/kept.rs");
}

// routes.rs, verbatim:
@ROUTES@

/// A deterministic generator, so a failure reproduces.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

fn fail(what: &str, case: &str, rust: &str, k: &str) -> ! {
    eprintln!("MISMATCH {what}\n case: {case}\n rust: {rust}\n k:    {k}");
    std::process::exit(1)
}

/// The Rust verdict as K reports it: 1, 0, or -2 for a panic.
fn verdict(f: impl FnOnce() -> bool + std::panic::UnwindSafe) -> i64 {
    match std::panic::catch_unwind(f) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -2,
    }
}

/// The Rust verdict as K reports it, -2 for a panic.
fn caught<T>(f: impl FnOnce() -> T) -> Result<T, i64> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| -2)
}

#[derive(Default)]
struct Tally {
    plans: usize,
    nodes: usize,
    sensitive: usize,
    slots: usize,
    frames: usize,
    kept_plans: usize,
    kept: usize,
}

/// K's kept_controls as (node, slot, region) triples, or its code.
fn k_kept(plan: &Plan, v: &plan_view::View, owners: &[u32], router: u32) -> Result<Vec<(u32, u32, u32)>, i64> {
    let mut dst = vec![0u32; 3 * plan.nodes.len() + 3];
    let n = kk::web_turns_kept_controls(
        &v.nodes, &v.regions, &v.arms, &v.bindings, &v.handlers, &v.strs, owners, &plan.code,
        &v.text, router, &mut dst,
    )
    .expect("K call");
    if n < 0 {
        return Err(n);
    }
    Ok((0..n as usize).map(|i| (dst[3 * i], dst[3 * i + 1], dst[3 * i + 2])).collect())
}

/// Compare every node, the any-node guard, every slot's visit frame (and
/// one slot past the end) and the kept controls.
fn compare(plan: &Plan, case: &str, t: &mut Tally) -> usize {
    let v = plan_view::view(plan);
    for (i, node) in plan.nodes.iter().enumerate() {
        let rust = verdict(std::panic::AssertUnwindSafe(|| sensitive(plan, &node)));
        let k = ks::web_turns_sensitive(&v.nodes, &v.bindings, &v.strs, &plan.code, &v.text, i as u32)
            .expect("K call");
        if rust != k {
            fail("sensitive", &format!("{case} node {i}"), &rust.to_string(), &k.to_string());
        }
        t.sensitive += (rust == 1) as usize;
    }
    t.nodes += plan.nodes.len();
    let rust = verdict(std::panic::AssertUnwindSafe(|| {
        plan.nodes.iter().any(|node| sensitive(plan, &node))
    }));
    let k = ks::web_turns_any_sensitive(&v.nodes, &v.bindings, &v.strs, &plan.code, &v.text).expect("K call");
    if rust != k {
        fail("any sensitive", case, &rust.to_string(), &k.to_string());
    }
    let owners: Vec<u32> = plan.slots.iter().map(|s| s.owner.map_or(plan_view::NONE, |a| a.0)).collect();
    let router = plan.router.map_or(plan_view::NONE, |s| s.0);
    for slot in 0..=plan.slots.len() {
        let rust = match caught(|| visit_frame(plan, slot)) {
            Ok(Some(r)) => i64::from(r.0),
            Ok(None) => -1,
            Err(e) => e,
        };
        let k = kk::web_turns_visit_frame(&v.regions, &v.arms, &owners, &plan.code, router, slot as u32)
            .expect("K call");
        if rust != k {
            fail("visit_frame", &format!("{case} slot {slot}"), &rust.to_string(), &k.to_string());
        }
        t.frames += (rust >= 0) as usize;
    }
    t.slots += plan.slots.len();
    let rust = caught(|| kept_controls(plan)).map(|m| {
        m.into_iter().map(|(n, (s, r))| (n.0, s as u32, r.0)).collect::<Vec<_>>()
    });
    let k = k_kept(plan, &v, &owners, router);
    if rust != k {
        fail("kept_controls", case, &format!("{rust:?}"), &format!("{k:?}"));
    }
    let kept = k.map_or(0, |k| k.len());
    t.kept += kept;
    t.kept_plans += (kept > 0) as usize;
    t.plans += 1;
    kept
}

fn sources(rust: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut walk = vec![rust.join("web/tests/routes"), rust.join("apps"), rust.join("contract/corpus")];
    while let Some(dir) = walk.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk.push(p);
            } else if p.extension().is_some_and(|x| x == "contract") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

const TYPES: &[&str] = &[
    "password", "PASSWORD", "Password", "pAsSwOrD", "passwor", "passwords", "text", "email",
    "pass word", " password", "password ", "\\u{212A}", "pa\\u{73}sword", "checkbox", "",
];
const TOKENS: &[&str] = &[
    "off", "OFF", "Off", "on", "of", "offf", "one-time-code", "ONE-TIME-CODE", "one-time-cod",
    "current-password", "Current-Password", "new-password", "NEW-PASSWORD", "new-passwords",
    "password", "transaction-currency", "transaction-amount", "TRANSACTION-AMOUNT",
    "transaction", "cc-number", "CC-EXP", "cc-", "Cc-csc", "cc", "c", "ccnumber", "xcc-number",
    "section-login", "section-checkout", "billing", "shipping", "webauthn", "name", "email",
    "username", "o\\u{66}f", "\\u{FF4F}ff", "c\\u{63}-x",
];
const SEPARATORS: &[&str] = &[" ", " ", "  ", "\\t", "\\n", "\\u{c}", "\\u{d}", "\\u{b}", "\\u{a0}", "\\u{85}"];

fn autocomplete(r: &mut Rng) -> String {
    let n = r.below(4);
    let mut s = String::new();
    if r.below(4) == 0 {
        s.push_str(r.pick(SEPARATORS));
    }
    for i in 0..n {
        if i > 0 {
            s.push_str(r.pick(SEPARATORS));
        }
        s.push_str(r.pick(TOKENS));
    }
    if r.below(4) == 0 {
        s.push_str(r.pick(SEPARATORS));
    }
    s
}

/// An attribute to add to an input tag.
fn attribute(r: &mut Rng) -> String {
    match r.below(6) {
        0 | 1 => format!("type=\"{}\"", r.pick(TYPES)),
        2 | 3 => format!("autocomplete=\"{}\"", autocomplete(r)),
        4 => format!("type=\"checkbox\" autocomplete=\"{}\"", autocomplete(r)),
        _ => format!("type=\"{}\" autocomplete=\"{}\"", r.pick(TYPES), autocomplete(r)),
    }
}

/// A source with some `input ` tags given new attributes, or None when it
/// has none.
fn variant(src: &str, r: &mut Rng) -> Option<String> {
    let sites: Vec<usize> = src.match_indices("input ").map(|(i, _)| i).filter(|&i| {
        src[..i].rsplit('\n').next().is_some_and(|line| line.trim().is_empty())
    }).collect();
    if sites.is_empty() {
        return None;
    }
    let mut out = src.to_owned();
    let mut chosen: Vec<usize> = sites.iter().copied().filter(|_| r.below(2) == 0).collect();
    if chosen.is_empty() {
        chosen.push(sites[r.below(sites.len())]);
    }
    for &at in chosen.iter().rev() {
        let attr = attribute(r);
        out.insert_str(at + "input ".len(), &format!("{attr} "));
    }
    Some(out)
}

fn main() {
    // Rust's panics are verdicts here (-2); keep them off stderr.
    std::panic::set_hook(Box::new(|_| {}));
    let rust = Path::new("@RUST@");
    let mut t = Tally::default();
    let mut refused = 0;
    let mut variants = 0;
    let mut variant_refused = 0;
    let mut texts = vec![];
    for path in sources(rust) {
        let case = path.strip_prefix(rust).unwrap().display().to_string();
        let Ok(Ok(plan)) = std::panic::catch_unwind(|| contract::compile_path(&path)) else {
            refused += 1;
            continue;
        };
        compare(&plan, &case, &mut t);
        let src = std::fs::read_to_string(&path).unwrap();
        if src.contains("input ") && matches!(std::panic::catch_unwind(|| contract::compile(&src)), Ok(Ok(_))) {
            texts.push((case, src));
        }
    }
    // routes.rs tabs_own_editors_follow_plan_eligibility, on the K.
    let tabs = std::fs::read_to_string(rust.join("apps/web-fixture/tabs/app.contract")).unwrap();
    let input = "input aria-label=\"Draft\"";
    let draft = "Draft(active=e.id == top(nav).id)";
    assert_eq!(tabs.matches(input).count(), 1);
    assert_eq!(tabs.matches(draft).count(), 1);
    let eligibility = [
        (tabs.clone(), 1),
        (tabs.replacen(input, "input type=\"password\" aria-label=\"Draft\"", 1), 0),
        (tabs.replacen(draft, &format!("for copy in [1, 2] key=copy\n                {draft}"), 1), 0),
    ];
    for (i, (source, want)) in eligibility.iter().enumerate() {
        let plan = contract::compile(source).unwrap();
        let got = compare(&plan, &format!("tabs eligibility {i}"), &mut t);
        if got != *want {
            fail("tabs eligibility", &i.to_string(), &want.to_string(), &got.to_string());
        }
    }
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let per = 2000 / texts.len().max(1) + 1;
    for (case, src) in &texts {
        for j in 0..per {
            let Some(text) = variant(src, &mut r) else { break };
            variants += 1;
            let Ok(Ok(plan)) = std::panic::catch_unwind(|| contract::compile(&text)) else {
                variant_refused += 1;
                continue;
            };
            compare(&plan, &format!("{case} variant {j}:\n{text}"), &mut t);
        }
    }
    println!(
        "{{\"plans\": {}, \"nodes\": {}, \"sensitive\": {}, \"slots\": {}, \"visit_frames\": {}, \"kept_plans\": {}, \"kept\": {}, \"sources_refused\": {refused}, \"variant_sources\": {}, \"variants\": {variants}, \"variants_refused\": {variant_refused}}}",
        t.plans, t.nodes, t.sensitive, t.slots, t.frames, t.kept_plans, t.kept, texts.len()
    );
}
