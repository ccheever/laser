use crate::{key, replay, walk, Seed};
use exact_core_route::Routes;
use exact_engine_api::Engine;
use exact_plan::Plan;
use exact_plan_observe as persist;
use exact_route::{Entry, Router};
use exact_session::api::{Answer, Op};
use exact_session::{Carries, Carrying, Provenance, Resolved};
use exact_session_verify_api::{Claim, Counterexample, Evidence, Fact, Walked};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

pub struct Projection<'a> {
    plan: &'a Plan,
    routing: Option<(exact_plan::SlotsId, Routes)>,
}

#[derive(Debug)]
struct Visit<'a> {
    index: usize,
    name: &'a str,
    path: Vec<(&'a str, &'a str)>,
}

struct Location<'a> {
    url: &'a str,
    tab: &'a str,
    tab_index: usize,
    parents: Vec<Option<Visit<'a>>>,
    leaf: Visit<'a>,
    query: Vec<(&'a str, String)>,
}

fn issue(op: u32, a: bool, b: bool, n: u64, m: u64, x: &str, y: &str) -> u64 {
    vfy::vfy_url(op, a, b, n, m, x.as_bytes(), y.as_bytes()).unwrap()
}
fn action(op: u32, a: bool, b: bool) -> u64 {
    issue(op, a, b, 0, 0, "", "")
}
fn same(x: &str, y: &str) -> bool {
    issue(1, false, false, 0, 0, x, y) == 1
}
fn require<T>(x: Option<T>, err: u32) -> Result<T, String> {
    match (issue(0, x.is_some(), false, err.into(), 0, "", ""), x) {
        (1, Some(v)) => Ok(v),
        (k, None) => Err(msg(k as u32)),
        _ => unreachable!(),
    }
}
fn render(op: u32, x: &str, y: &str, z: &str, u: &str, n: u64, m: u64) -> String {
    let mut dst = vec![0; 240 + 12 * x.len() + y.len() + z.len() + u.len()];
    let size = vfy::vfy_url_text(
        op,
        &[],
        x.as_bytes(),
        y.as_bytes(),
        z.as_bytes(),
        u.as_bytes(),
        n,
        m,
        &mut dst,
    )
    .unwrap();
    assert!(size > 0 && size <= dst.len() as u64);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
fn text(op: u32, x: &str, y: &str) -> String {
    render(op, x, y, "", "", 0, 0)
}
fn one(op: u32, x: &str) -> String {
    text(op, x, "")
}
fn msg(op: u32) -> String {
    one(op, "")
}
fn parts(s: &str, mode: u32) -> impl Iterator<Item = &str> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let span = vfy::vfy_url_part(s.as_bytes(), mode, at, &mut []).unwrap();
        if span == 0 {
            return None;
        }
        let end = span as u32;
        at = end + 1;
        Some(&s[(span >> 32) as usize - 1..end as usize])
    })
}
fn index(s: &str) -> Option<usize> {
    let mut out = [0];
    (vfy::vfy_url_part(s.as_bytes(), 2, 0, &mut out).unwrap() == 1).then_some(out[0] as usize)
}
fn pair_list<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let all = pairs
        .map(|(x, y)| text(7, &one(60, x), &one(60, y)))
        .reduce(|a, b| text(8, &a, &b))
        .unwrap_or_default();
    one(9, &all)
}
fn visit<'a>(index: usize, entry: &'a Entry, pattern: &'a str) -> Visit<'a> {
    let path = parts(pattern, 0)
        .map(|p| (p, entry.params.get(p).map_or("", String::as_str)))
        .collect();
    Visit {
        index,
        name: &entry.name,
        path,
    }
}
impl<'a> Projection<'a> {
    pub fn new(plan: &'a Plan) -> Result<Self, String> {
        let routing = match (action(4, plan.router.is_some(), false), plan.router) {
            (2, Some(slot)) => Some((slot, Routes::new(plan).map_err(|e| one(1, &e.to_string()))?)),
            (1, None) => None,
            _ => unreachable!(),
        };
        Ok(Self { plan, routing })
    }
    fn read(
        &self,
        state: impl FnOnce(&str) -> Result<String, String>,
    ) -> Result<Option<Router>, String> {
        let (id, routes) = match (action(4, self.routing.is_some(), false), &self.routing) {
            (2, Some(pair)) => pair,
            (1, None) => return Ok(None),
            _ => unreachable!(),
        };
        let slot = self.plan.slot(*id);
        let raw = state(self.plan.str(slot.name))?;
        let value = require(
            persist::decode_observed(self.plan, slot.ty, &raw, |_| {}),
            2,
        )?;
        Ok(Some(require(routes.router(&value), 3)?))
    }
    fn location<'s>(&'s self, url: &'s str, router: &'s Router) -> Result<Location<'s>, String> {
        let p = self.plan;
        let (tab_index, tab) = require(
            router
                .tabs
                .iter()
                .enumerate()
                .find(|(_, t)| same(&t.name, &router.tab)),
            4,
        )?;
        let top = require(tab.stack.last(), 5)?;
        let mut count = issue(14, false, false, tab.stack.len() as u64, 0, "", "") as usize;
        let row = require(p.routes.iter().find(|r| same(p.str(r.name), &top.name)), 6)?;
        let leaf = visit(count, top, p.str(row.pattern));
        let query = p
            .query_params
            .iter()
            .map(|q| {
                let name = p.str(q.name);
                (name, exact_route::search_param(top, name))
            })
            .collect();
        let mut parents = vec![];
        let mut parent = row.parent;
        while let Some(id) = parent {
            let r = &p.routes[id.0 as usize];
            let mut i = count;
            let mut found = None;
            while i > 0 {
                i = issue(14, false, false, i as u64, 0, "", "") as usize;
                let e = &tab.stack[i];
                if same(p.str(r.name), &e.name) {
                    found = Some(visit(i, e, p.str(r.pattern)));
                    count = i;
                    break;
                }
            }
            parents.push(found);
            parent = r.parent;
        }
        Ok(Location {
            url,
            tab: &tab.name,
            tab_index,
            parents,
            leaf,
            query,
        })
    }
}
impl Location<'_> {
    fn key(&self) -> String {
        let mut path = String::new();
        for v in self
            .parents
            .iter()
            .rev()
            .map(Option::as_ref)
            .chain([Some(&self.leaf)])
        {
            let atom = match (action(4, v.is_some(), false), v) {
                (1, None) => msg(11),
                (2, Some(v)) => text(10, &one(60, v.name), &pair_list(v.path.iter().copied())),
                _ => unreachable!(),
            };
            path.push_str(&atom);
        }
        render(
            12,
            &one(60, self.url),
            &one(60, self.tab),
            &path,
            &pair_list(self.query.iter().map(|(x, y)| (*x, y.as_str()))),
            0,
            0,
        )
    }
    fn assertion(&self, cold: &Self, slot: &str) -> Option<Assertion> {
        let found = |path, value: &str| {
            Some(Assertion {
                path,
                value: value.into(),
            })
        };
        let field =
            |i: usize, name: &str| render(14, slot, name, "", "", self.tab_index as u64, i as u64);
        if !same(self.tab, cold.tab) {
            return found(one(13, slot), cold.tab);
        }
        if !same(self.leaf.name, cold.leaf.name) {
            return found(field(self.leaf.index, &msg(15)), cold.leaf.name);
        }
        let parents = || self.parents.iter().zip(&cold.parents);
        for (a, b) in parents() {
            if action(2, a.is_some(), b.is_some()) == 3 {
                return found(field(self.leaf.index, &msg(15)), b.as_ref()?.name);
            }
        }
        for (a, b) in parents()
            .filter_map(|(a, b)| {
                if action(2, a.is_some(), b.is_some()) == 4 {
                    Some((a.as_ref()?, b.as_ref()?))
                } else {
                    None
                }
            })
            .chain([(&self.leaf, &cold.leaf)])
        {
            for ((name, x), (_, y)) in a.path.iter().zip(&b.path) {
                if !same(x, y) {
                    return found(field(a.index, &one(16, name)), y);
                }
            }
        }
        let l = pair_list(self.query.iter().map(|(x, y)| (*x, y.as_str())));
        let r = pair_list(cold.query.iter().map(|(x, y)| (*x, y.as_str())));
        if action(3, !same(self.url, cold.url), !same(&l, &r)) == 6 {
            return found(field(self.leaf.index, &msg(17)), cold.url);
        }
        None
    }
}
struct Assertion {
    path: String,
    value: String,
}

struct Difference {
    path: Vec<walk::Input>,
    key: u64,
    assertion: Option<Assertion>,
    detail: String,
}

#[derive(Default)]
pub struct Checks {
    first: Option<Difference>,
    gap: Option<String>,
    #[cfg(test)]
    opens: u64,
    #[cfg(test)]
    projections: u64,
}

impl Checks {
    pub fn check<E, M>(
        &mut self,
        engine: &E,
        seen: &walk::Seen,
        make: &M,
        world: &mut crate::world::World,
        context: &walk::Context<'_>,
        seed: Option<Seed>,
    ) where
        E: Engine + Carries + Resolved + Provenance + walk::Inspect,
        M: Fn() -> Result<E, String>,
    {
        let projection = context.urls;
        let url = &seen.observed.url;
        let fork = one(18, url);
        #[cfg(test)]
        let extra = seed == Some(Seed::UrlExtraOpen);
        #[cfg(not(test))]
        let extra = false;
        let mut attempt = || -> Result<Option<Difference>, String> {
            if let Some(why) = context.journal.panicked(&fork) {
                return Err(one(19, &why));
            }
            context.journal.fork(&fork);
            let opened = catch_unwind(AssertUnwindSafe(|| -> Result<E, String> {
                let mut e = None;
                for _ in 0..action(4, extra, false) {
                    #[cfg(test)]
                    {
                        self.opens += 1
                    }
                    let mut fresh = make()?;
                    drop(walk::drive(
                        &mut fresh,
                        world,
                        &[walk::Input::Open(url.clone())],
                    )??);
                    e = Some(fresh);
                }
                Ok(e.unwrap())
            }));
            context.journal.done();
            let cold = opened.map_err(|_| msg(20))??;
            let read = |e: &E| {
                projection.read(|name| require(e.state(&[name.into()])?.into_iter().next(), 21))
            };
            let (live, other) = (read(engine), read(&cold));
            #[cfg(test)]
            if projection.routing.is_some() {
                self.projections += 2
            }
            let (live, other) = (live?, other?);
            let reopened = cold.url();
            match issue(5, live.is_some(), other.is_some(), 0, 0, url, &reopened) {
                8 => return Ok(None),
                9 => return Err(one(22, &reopened)),
                7 => (),
                _ => unreachable!(),
            }
            let (a, b) = (live.unwrap(), other.unwrap());
            let (x, y) = (
                projection.location(url, &a)?,
                projection.location(&reopened, &b)?,
            );
            let (l, r) = (x.key(), y.key());
            if issue(
                6,
                seed == Some(Seed::UrlUsesLive),
                false,
                key::digest(l.as_bytes()),
                key::digest(r.as_bytes()),
                "",
                "",
            ) == 8
            {
                return Ok(None);
            }
            let plan = projection.plan;
            let slot = plan.str(plan.slot(require(plan.router, 23)?).name);
            Ok(Some(Difference {
                key: seen.observed.key,
                path: seen.path.clone(),
                assertion: x.assertion(&y, slot),
                detail: render(24, url, &l, &r, "", 0, 0),
            }))
        };
        match attempt() {
            Ok(Some(d)) if action(7, true, self.first.is_some()) == 11 => self.first = Some(d),
            Err(s) if action(7, false, self.gap.is_some()) == 12 => {
                self.gap = Some(text(25, url, &s))
            }
            _ => (),
        }
    }
    pub fn claim(
        &self,
        walked: &Walked,
        replay: crate::facts::Replay<'_>,
        app: &Path,
        carrying: Carrying,
        plan: &Plan,
    ) -> Claim {
        let mut w = walked.clone();
        w.varied.push(msg(26));
        w.fixed.push(msg(27));
        let states = w.states;
        let evidence = Evidence::of(w);
        let counted = |op| render(op, "", "", "", "", states, 0);
        match issue(
            8,
            self.first.is_some(),
            self.gap.is_some(),
            states,
            0,
            "",
            "",
        ) {
            14 => return Claim::unknown(Fact::Urls, msg(28), msg(29)),
            15 => {
                return Claim::unknown(Fact::Urls, one(30, self.gap.as_ref().unwrap()), counted(31))
            }
            16 => return Claim::held(Fact::Urls, evidence, counted(32), vec![]),
            13 => (),
            _ => unreachable!(),
        }
        let d = self.first.as_ref().unwrap();
        let test = || {
            let run = replay(&d.path, false)?;
            let a = require(d.assertion.as_ref(), 33)?;
            let c = Counterexample {
                inputs: d.path.iter().map(walk::Input::to_string).collect(),
            };
            let replayed = c.replayed(d.key, run.key, run.checkpoint, run.inputs.clone())?;
            let source = test_contract(&run.inputs, a)?;
            let (inputs, checkpoint) = replay_test(app, carrying, plan, &source, a)?;
            replayed.with_test_contract(source, &inputs, &checkpoint)
        };
        let result = test();
        match (action(9, result.is_ok(), false), result) {
            (17, Ok(c)) => Claim::refuted(Fact::Urls, evidence, c, d.detail.clone(), vec![]),
            (18, Err(s)) => Claim::unknown(Fact::Urls, one(34, &s), d.detail.clone()),
            _ => unreachable!(),
        }
    }
}
fn test_contract(inputs: &[String], a: &Assertion) -> Result<String, String> {
    let mut source = msg(35);
    let steps = replay::test_steps(inputs)?;
    for (i, s) in steps.iter().enumerate() {
        source.push_str(&one(37, s));
        if issue(10, false, false, (i + 1) as u64, 0, "", "") == 19 {
            source.push_str(&one(37, &msg(36)))
        }
    }
    if steps.is_empty() {
        panic!("insertion index (is 1) should be <= len (is 0)")
    }
    Ok(text(
        56,
        &source,
        &text(38, &a.path, &replay::quote(&a.value)),
    ))
}
fn replay_test(
    app: &Path,
    carrying: Carrying,
    plan: &Plan,
    source: &str,
    a: &Assertion,
) -> Result<(Vec<String>, String), String> {
    use contract_syntax::{Expr, StateComparison, Step};
    let tests = contract::tests(source).map_err(|e| one(39, &e.to_string()))?;
    let single = |n: usize| issue(15, false, false, n as u64, 0, "", "") == 1;
    if !single(tests.len()) {
        return Err(msg(40));
    }
    let (last, steps) = require(tests[0].steps.split_last(), 41)?;
    let Step::ExpectState {
        name,
        comparison: StateComparison::Equal,
        value: Expr::Str(expected, _),
        ..
    } = last
    else {
        return Err(msg(41));
    };
    if !same(name, &a.path) || !same(expected, &a.value) {
        return Err(msg(42));
    }
    let mode = exact_session::test_driver::CompileMode::Verification;
    replay::with_session(app, carrying, (None, mode), |client| {
        for s in steps {
            replay::test_step(client, s)?
        }
        let mut path = parts(name, 1);
        let root = path.next().unwrap();
        let first = require(path.next(), 43)?;
        let slot = require(plan.router, 23)?;
        let state = exact_session_host::StateRead {
            paths: vec![root.into()],
            schema: persist::state_schema(plan)?,
        };
        let call = |op| client.call(op).map_err(|r| r.message);
        let Answer::State(state) = call(Op::State(state))? else {
            return Err(msg(44));
        };
        let state = state?;
        if !single(state.len()) {
            return Err(msg(45));
        }
        let mut ty = plan.slot(slot).ty;
        let mut value = require(persist::decode_observed(plan, ty, &state[0], |_| {}), 46)?;
        use exact_plan::Value;
        for part in std::iter::once(first).chain(path) {
            let row = plan.type_(ty);
            match (
                action(
                    11,
                    matches!(value, Value::Record(_)),
                    matches!(value, Value::List(_)),
                ),
                &value,
            ) {
                (21, Value::Record(fields)) => {
                    let (i, f) = require(
                        row.fields
                            .iter()
                            .map(|id| plan.field(id))
                            .enumerate()
                            .find(|(_, f)| same(plan.str(f.name), part)),
                        47,
                    )?;
                    value = require(fields.get(i).cloned(), 48)?;
                    ty = f.ty;
                }
                (22, Value::List(items)) => {
                    let i = require(index(part), 49)?;
                    value = require(items.get(i).cloned(), 50)?;
                    ty = require(row.elem, 51)?;
                }
                _ => return Err(msg(52)),
            }
        }
        if same(require(value.as_str(), 53)?, expected) {
            return Err(msg(54));
        }
        let Answer::Record(record) = call(Op::Record(exact_session::api::Range::Since(None)))?
        else {
            return Err(msg(55));
        };
        let inputs = record
            .into_iter()
            .filter(|r| {
                action(
                    12,
                    matches!(r.input, exact_session::api::Input::Deliver { .. }),
                    false,
                ) == 24
            })
            .map(|r| r.input.to_string())
            .collect();
        Ok(((inputs, client.checkpoint()), false))
    })
}
#[cfg(test)]
#[path = "urls_tests.rs"]
mod tests;
