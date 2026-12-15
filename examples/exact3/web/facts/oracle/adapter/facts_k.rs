//! Thin adapter over the facts K library: the plan's rows in the word
//! layouts facts/*.lsrk read, and a trace of every call in test builds.
use crate::plan::Plan;
use exact_plan::BindingKind;

/// Appends `entry` to the call trace named by FACTS_TRACE at build time.
pub(crate) fn traced(entry: &str) {
    if let Some(path) = option_env!("FACTS_TRACE") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
            // One write per line: tests run on many threads and in many
            // processes, and O_APPEND keeps a single small write whole.
            let _ = f.write_all(format!("{entry}\n").as_bytes());
        }
    }
}

/// A K answer that is not a value of the documented range is a broken
/// table, never a plan the Rust code would accept.
pub(crate) fn answer(entry: &str, got: Result<i64, web_facts_k::LaserError>) -> i64 {
    traced(entry);
    match got {
        Ok(n) => n,
        Err(e) => panic!("facts K {entry} trapped: {e:?}"),
    }
}

pub(crate) struct Navigation {
    pub nodes: Vec<u32>,
    pub handlers: Vec<u32>,
    pub bindings: Vec<u32>,
    pub args: Vec<u32>,
    pub actions: Vec<u32>,
    pub inputs: Vec<u32>,
}

/// snapshot.lsrk layouts: nodes (first handler, count, first binding,
/// count), handlers (event, action, first argument, count), bindings
/// (kind, id, code span), arguments and action bodies as code spans.
pub(crate) fn navigation(plan: &Plan) -> Navigation {
    let mut t = Navigation {
        nodes: Vec::new(),
        handlers: Vec::new(),
        bindings: Vec::new(),
        args: Vec::new(),
        actions: Vec::new(),
        inputs: plan.facts.route_inputs.iter().map(|&i| i as u32).collect(),
    };
    for n in plan.nodes.iter() {
        t.nodes.extend([n.handlers.start, n.handlers.len, n.bindings.start, n.bindings.len]);
    }
    for h in plan.handlers.iter() {
        t.handlers.extend([h.event as u32, h.action.0, h.args.start, h.args.len]);
    }
    for i in 0..plan.bindings.len() {
        let b = plan.binding(exact_plan::BindingsId(i as u32));
        let kind = if b.kind == BindingKind::Prop { 0 } else { 1 };
        t.bindings.extend([kind, b.id as u32, b.expr.offset, b.expr.len]);
    }
    for a in plan.args.iter() {
        t.args.extend([a.expr.offset, a.expr.len]);
    }
    for a in plan.actions.iter() {
        t.actions.extend([a.body.offset, a.body.len]);
    }
    t
}

pub(crate) fn span(text: &mut Vec<u8>, s: &str) -> [u32; 2] {
    let at = text.len() as u32;
    text.extend(s.as_bytes());
    [at, s.len() as u32]
}

/// Writes with a K writer into a buffer that grows until the answer fits.
pub(crate) fn write(entry: &str, mut f: impl FnMut(&mut [u8]) -> Result<i64, web_facts_k::LaserError>) -> String {
    let mut size = 256;
    loop {
        let mut dst = vec![0u8; size];
        let n = answer(entry, f(&mut dst));
        if n >= 0 {
            dst.truncate(n as usize);
            return String::from_utf8(dst).expect("facts K writes UTF-8");
        }
        assert!(size < 1 << 24, "facts K {entry} refused every size");
        size *= 4;
    }
}
