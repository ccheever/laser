//! Values supplied by the browser in addition to a handler's authored arguments.
//! Adapter: every decision is facts/payloads.lsrk over web's shared plan
//! view (shared/plan_view.lsrk). Rust fills the view, passes the facts
//! other owners hold (event dispositions, list windows, baked arms,
//! component regions) and applies K's requests to the visit_writes graph,
//! which owns expression values.
use super::Graph;
use crate::facts_k::traced;
use crate::shared_plan_view::{baked, view, View, NONE};
use crate::{
    events::{self, Disposition},
    plan::Plan,
};
use exact_plan::{Code, EventKind, NodesId, NodesRow};

type Parameter = (usize, usize);

/// R9: a build with FACTS_BYPASS naming an entry skips K there and returns
/// the empty answer; the linked check requires the suites to fail.
fn bypass(entry: &str) -> bool {
    option_env!("FACTS_BYPASS") == Some(entry)
}

/// 2 words per EventKind ordinal: lowered (0/1) and the carried value.
fn dispositions() -> Vec<u32> {
    let mut words = Vec::new();
    for kind in EventKind::ALL.iter() {
        match events::disposition(*kind) {
            Disposition::Lowered(row) => words.extend([1, row.carried as u32]),
            _ => words.extend([0, 0]),
        }
    }
    words
}

fn k<T>(entry: &str, got: Result<T, web_facts_k::LaserError>) -> T {
    traced(entry);
    got.unwrap_or_else(|e| panic!("facts K {entry} trapped: {e:?}"))
}

fn index(x: u32) -> usize {
    assert_ne!(x, NONE, "facts K returned an absent reference");
    x as usize
}

pub(super) fn has_credential_events(plan: &exact_plan::Plan) -> bool {
    if bypass("credential") {
        return false;
    }
    let v = view(plan);
    k(
        "web_address_credential_events",
        web_facts_k::web_address_credential_events(&v.handlers, &v.actions, &dispositions()),
    )
}

pub(super) fn control(node: &NodesRow) -> bool {
    if bypass("control") {
        return false;
    }
    k("web_address_control", web_facts_k::web_address_control(node.node_type as u32))
}

fn inputs(plan: &Plan) -> Vec<u32> {
    plan.facts.route_inputs.iter().map(|&i| i as u32).collect()
}

/// Calls a K writer into a buffer that grows until the answer fits; -1 is
/// a short buffer, any other negative answer is returned.
fn grow(entry: &str, mut f: impl FnMut(&mut [u32]) -> Result<i64, web_facts_k::LaserError>) -> Result<Vec<u32>, i64> {
    let mut size = 64;
    loop {
        let mut dst = vec![0u32; size];
        let n = k(entry, f(&mut dst));
        if n >= 0 {
            dst.truncate(n as usize);
            return Ok(dst);
        }
        if n != -1 || size >= 1 << 24 {
            return Err(n);
        }
        size *= 4;
    }
}

pub(super) fn seeds(plan: &Plan, fields: Vec<usize>) -> Vec<(usize, Vec<Parameter>)> {
    if bypass("seeds") {
        return Vec::new();
    }
    let v = view(plan);
    let fields: Vec<u32> = fields.into_iter().map(|f| f as u32).collect();
    let inputs = inputs(plan);
    let words = grow("web_address_seeds", |dst| {
        web_facts_k::web_address_seeds(
            &fields, &v.nodes, &v.regions, &v.arms, &v.bindings, &v.handlers, &v.actions, &inputs, dst,
        )
    })
    .unwrap_or_else(|n| panic!("facts K web_address_seeds refused the plan: {n}"));
    let mut seeds = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let (site, count) = (words[at] as usize, words[at + 1] as usize);
        let pairs = words[at + 2..at + 2 + 2 * count]
            .chunks(2)
            .map(|p| (p[0] as usize, p[1] as usize))
            .collect();
        seeds.push((site, pairs));
        at += 2 + 2 * count;
    }
    seeds
}

fn connect(
    graph: &mut Graph,
    plan: &Plan,
    site: NodesId,
    code: Code,
    parameter: Parameter,
) -> Result<(), String> {
    let node = plan.node(site);
    let scope = graph.site_scope(plan, node.parent, node.arm);
    let value = graph.code(plan, code, 0, scope, None)?;
    graph.edge(value, graph.actions[parameter.0].params + parameter.1);
    Ok(())
}

fn requests(plan: &Plan, v: &View) -> Result<Vec<u32>, String> {
    let windowed: Vec<u32> = (0..plan.nodes.len())
        .map(|i| crate::list_window::pitch(plan, NodesId(i as u32)).is_some_and(|w| w.scroll) as u32)
        .collect();
    let baked = baked(
        plan.regions.len(),
        plan.baked_arms().iter().map(|(r, &i)| (r.0 as usize, i)),
    );
    let component: Vec<u8> = (0..plan.regions.len())
        .map(|i| plan.is_component_region(exact_plan::RegionsId(i as u32)) as u8)
        .collect();
    let events = dispositions();
    let inputs = inputs(plan);
    let mut select = vec![0u32; plan.nodes.len()];
    grow("web_address_attach", |dst| {
        web_facts_k::web_address_attach(
            &v.nodes, &v.regions, &v.arms, &v.bindings, &v.handlers, &v.actions, &v.strs, &plan.code,
            &v.text, &events, &inputs, &windowed, &baked, &component, &mut select, dst,
        )
    })
    .map_err(|n| match n {
        -2 => "a windowed scroll record needs its keyed list".to_string(),
        n => panic!("facts K web_address_attach refused the plan: {n}"),
    })
}

pub(super) fn attach(graph: &mut Graph, plan: &Plan) -> Result<(), String> {
    if bypass("attach") {
        return Ok(());
    }
    let v = view(plan);
    for r in requests(plan, &v)?.chunks(5) {
        let (site, parameter) = (NodesId(r[1]), (index(r[3]), index(r[4])));
        if r[0] == 1 {
            // A scroll key: the windowed list's keyed region.
            let region = &plan.regions[index(r[2])];
            let scope = graph.scope(region.arms.iter().next());
            let key = graph.code(plan, region.key, 0, scope, None)?;
            graph.edge(key, graph.actions[parameter.0].params + parameter.1);
        } else {
            connect(graph, plan, site, plan.binding(exact_plan::BindingsId(r[2])).expr, parameter)?;
        }
    }
    Ok(())
}
