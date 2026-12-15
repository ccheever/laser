use crate::replay::Reached;
use crate::walk::{Input, Walk};
use crate::{Options, Seed};
use exact_session_verify_api::{Claim, Counterexample, Evidence, Fact, Validation};
use std::path::Path;
include!("fact_names.rs");

pub struct Route {
    pub name: String,
    pub url: String,
    pub number: u32,
}
pub type Replay<'a> = &'a dyn Fn(&[Input], bool) -> Result<Reached, String>;
fn render(op: u32, job: &[u64], x: &str, y: &str, z: &str, u: &str, n: u64, m: u64) -> String {
    let mut dst = vec![0; 512 + x.len() * 12 + y.len() + z.len() + u.len()];
    let size = vfy::vfy_fact_text(
        op,
        job,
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
fn line(op: u32, x: &str, y: &str, n: u64, m: u64) -> String {
    render(op, &[0; 6], x, y, "", "", n, m)
}
fn msg(op: u32) -> String {
    line(op, "", "", 0, 0)
}
fn join(op: u32, values: impl Iterator<Item = String>) -> String {
    values
        .reduce(|x, y| line(op, &x, &y, 0, 0))
        .unwrap_or_default()
}
pub(crate) fn joined(path: &[Input]) -> String {
    join(1, path.iter().map(Input::to_string))
}
fn step(op: u32, a: bool, b: bool, n: u64, m: u64) -> u32 {
    vfy::vfy_fact(&mut [0; 5], op, a, b, n, m, &[], &[]).unwrap()
}
fn equal(a: &str, b: &str) -> bool {
    vfy::vfy_fact(
        &mut [0; 5],
        11,
        false,
        false,
        0,
        0,
        a.as_bytes(),
        b.as_bytes(),
    )
    .unwrap()
        == 1
}
struct Run<'a> {
    walk: &'a Walk,
    replay: Replay<'a>,
    misplaced: bool,
}
impl Run<'_> {
    fn evidence(&self) -> Evidence {
        Evidence::of(self.walk.walked.clone())
    }
    fn refute(
        &self,
        fact: Fact,
        path: &[Input],
        key: u64,
        panics: bool,
        detail: String,
        assumes: Vec<String>,
    ) -> Claim {
        let mut j = [0; 5];
        let op = vfy::vfy_fact(
            &mut j,
            2,
            self.misplaced,
            false,
            path.len() as u64,
            0,
            &[],
            &[],
        )
        .unwrap();
        if op == 3 {
            panic!("attempt to subtract with overflow")
        }
        let path = &path[..j[0] as usize];
        let counter = Counterexample {
            inputs: path.iter().map(Input::to_string).collect(),
        };
        let result = (self.replay)(path, panics)
            .and_then(|r| counter.replayed(key, r.key, r.checkpoint, r.inputs));
        match (step(3, result.is_ok(), false, 0, 0), result) {
            (4, Ok(c)) => Claim::refuted(fact, self.evidence(), c, detail, assumes),
            (5, Err(why)) => Claim::unknown(fact, line(10, &why, "", 0, 0), detail),
            _ => unreachable!(),
        }
    }
    fn runtime(&self) -> Claim {
        let w = self.walk;
        let assumes = vec![msg(5), msg(4)];
        let fact = Fact::NoRuntimeError;
        match step(4, !w.panicked.is_empty(), !w.declined.is_empty(), 0, 0) {
            6 | 7 => {
                let (path, why) = &w.panicked[0];
                let detail = line(8, &joined(path), why, w.panicked.len() as u64, 0);
                let before = w
                    .states
                    .iter()
                    .find(|s| s.path[..] == path[..path.len() - 1]);
                match (step(3, before.is_some(), false, 0, 0), before) {
                    (4, Some(s)) => self.refute(fact, path, s.observed.key, true, detail, assumes),
                    (5, _) => Claim::unknown(fact, msg(9), detail),
                    _ => unreachable!(),
                }
            }
            k @ (8 | 9) => {
                let mut d = line(6, "", "", w.walked.events, w.states.len() as u64);
                if k == 8 {
                    let (path, why) = &w.declined[0];
                    d = render(
                        7,
                        &[0; 6],
                        &d,
                        &joined(path),
                        why,
                        "",
                        w.declined.len() as u64,
                        0,
                    );
                }
                Claim::held(fact, self.evidence(), d, assumes)
            }
            _ => unreachable!(),
        }
    }
    fn controls(&self) -> Claim {
        let w = self.walk;
        let mut j = [0; 5];
        let fact = Fact::Controls;
        let assumes = vec![msg(11), msg(4)];
        for (i, s) in w.states.iter().enumerate() {
            vfy::vfy_fact(
                &mut j,
                5,
                s.observed.unread.is_some(),
                false,
                i as u64,
                0,
                &[],
                &[],
            )
            .unwrap();
            for (k, c) in s.observed.controls.iter().enumerate() {
                assert_eq!(
                    vfy::vfy_fact(
                        &mut j,
                        6,
                        false,
                        false,
                        i as u64,
                        k as u64,
                        c.name.as_bytes(),
                        c.role.as_bytes()
                    )
                    .unwrap(),
                    1
                )
            }
        }
        let size = w.states.len() as u64;
        let unread = || {
            let s = &w.states[j[2] as usize - 1].observed;
            (&s.url, s.unread.as_ref().unwrap())
        };
        let mut job = j;
        match vfy::vfy_fact(&mut job, 7, false, false, 0, 0, &[], &[]).unwrap() {
            13 => Claim::held(fact, self.evidence(), line(15, "", "", j[0], size), assumes),
            12 => {
                let (url, why) = unread();
                Claim::unknown(fact, line(12, why, url, 0, 0), line(13, "", "", j[1], size))
            }
            k @ (10 | 11) => {
                let note = if k == 10 {
                    let (url, why) = unread();
                    line(14, url, why, j[1], size)
                } else {
                    String::new()
                };
                let s = &w.states[j[3] as usize - 1];
                let c = &s.observed.controls[j[4] as usize - 1];
                let detail = render(
                    16,
                    &[0; 6],
                    &c.role,
                    &s.observed.url,
                    &line(61, &c.name, "", 0, 0),
                    &note,
                    c.node.into(),
                    0,
                );
                self.refute(fact, &s.path, s.observed.key, false, detail, assumes)
            }
            _ => unreachable!(),
        }
    }
    fn routes(&self, routes: &[Route]) -> Claim {
        let w = self.walk;
        let assumes = vec![msg(17), msg(18), msg(4)];
        let fact = Fact::Reachability;
        let mut missing = vec![];
        let mut how = vec![];
        let same = |r: &Route, n: Option<u32>| {
            step(
                8,
                n.is_some(),
                false,
                r.number.into(),
                n.unwrap_or_default().into(),
            ) == 1
        };
        for r in routes {
            match w.states.iter().find(|s| same(r, s.observed.route)) {
                None => missing.push(r),
                Some(s) => how.push(line(19, &r.name, &joined(&s.path), 0, 0)),
            }
        }
        let first = missing.first();
        let landed = first.and_then(|r| {
            w.states
                .iter()
                .find(|s| matches!(&s.path[..],[Input::Open(url)] if equal(url,&r.url)))
        });
        match step(
            9,
            !w.scene_limits.is_empty(),
            landed.is_some(),
            missing.len() as u64,
            0,
        ) {
            k @ (14 | 15) => {
                let d = line(20, &join(2, how.into_iter()), "", 0, 0);
                if k == 14 {
                    Claim::unknown(fact, msg(21), d)
                } else {
                    Claim::held(fact, self.evidence(), d, assumes)
                }
            }
            k @ (16 | 17) => {
                let url = &first.unwrap().url;
                let d = line(
                    22,
                    &join(2, missing.iter().map(|r| r.name.clone())),
                    "",
                    0,
                    0,
                );
                if k == 16 {
                    let why = w
                        .refused
                        .iter()
                        .find(|(u, _)| equal(u, url))
                        .map(|(_, s)| s.clone())
                        .unwrap_or_else(|| msg(23));
                    return Claim::unknown(fact, line(24, url, &why, 0, 0), d);
                }
                let s = landed.unwrap();
                if step(10, s.observed.unread.is_some(), false, 0, 0) == 18 {
                    return Claim::unknown(
                        fact,
                        line(25, url, s.observed.unread.as_ref().unwrap(), 0, 0),
                        d,
                    );
                }
                let name = routes
                    .iter()
                    .find(|r| same(r, s.observed.route))
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| msg(27));
                self.refute(
                    fact,
                    &s.path,
                    s.observed.key,
                    false,
                    render(26, &[0; 6], &d, url, &name, "", 0, 0),
                    assumes,
                )
            }
            _ => unreachable!(),
        }
    }
}
pub fn claims(
    walk: &Walk,
    routes: &[Route],
    replay: Replay,
    options: &Options,
    outcomes: [Claim; 3],
) -> Vec<Claim> {
    let r = Run {
        walk,
        replay,
        misplaced: options.seed == Some(Seed::Misplaced),
    };
    let mut out = vec![];
    let mut given = outcomes.map(Some);
    for i in 0.. {
        let c = match step(0, false, false, i, 0) {
            0 => break,
            1 => r.runtime(),
            2 => r.controls(),
            3 => r.routes(routes),
            k @ 4..=6 => given[k as usize - 4].take().unwrap(),
            _ => unreachable!(),
        }
        .assuming(&walk.scene_limits);
        if step(
            1,
            options.seed == Some(Seed::OmitsFact),
            c.fact() == Fact::SingleResults,
            0,
            0,
        ) == 1
        {
            out.push(c)
        }
    }
    out
}
pub fn termination(mut checked: contract::AppTermination, app: &Path, seed: Option<Seed>) -> Claim {
    let meter = line(60, "", "", exact_plan::bytecode::MAX_LIST_STEPS as u64, 0);
    let mut totals = [0; 6];
    let mut kinds: Vec<(&str, u64)> = vec![];
    let mut warnings = checked.refused;
    let mut sections = vec![];
    let path = app.canonicalize().unwrap_or_else(|_| app.to_path_buf());
    if vfy::vfy_termination(
        &mut totals,
        0,
        seed == Some(Seed::TerminationDropsWarning),
        0,
        0,
        &[],
        &[],
    )
    .unwrap()
        == 2
    {
        checked.entries[0].report.warnings.pop();
    }
    for e in checked.entries {
        let mut found = false;
        for i in 0..kinds.len() {
            match vfy::vfy_reason_order(e.kind.as_bytes(), kinds[i].0.as_bytes()).unwrap() {
                0 => {
                    kinds.insert(i, (e.kind, 1));
                    found = true;
                    break;
                }
                1 => {
                    kinds[i].1 += 1;
                    found = true;
                    break;
                }
                2 => (),
                _ => unreachable!(),
            }
        }
        if !found {
            kinds.push((e.kind, 1))
        }
        let r = e.report;
        let values = [
            r.render_loops as u64,
            r.max_render_rows,
            r.list_loops as u64,
            r.list_sites as u64,
            r.max_list_steps,
            r.declared_maxima as u64,
        ];
        let owner =
            match vfy::vfy_termination(&mut totals, 1, false, 0, 0, e.kind.as_bytes(), &values)
                .unwrap()
            {
                3 => msg(28),
                4 => line(29, e.kind, &e.name, 0, 0),
                _ => unreachable!(),
            };
        let mut counts = vec![];
        for (kind, visited, expected) in r.coverage.rows() {
            let (n, m) = (visited as u64, expected as u64);
            counts.push(line(30, kind, "", n, m));
            if vfy::vfy_termination(&mut totals, 2, false, n, m, &[], &[]).unwrap() == 5 {
                warnings.push(render(31, &totals, &e.source, &owner, kind, "", n, m))
            }
        }
        sections.push(line(32, &owner, &join(2, counts.into_iter()), 0, 0));
        for diag in r.warnings {
            let file = diag.file.as_deref().unwrap_or(Path::new(&e.source));
            let mut at = file
                .strip_prefix(&path)
                .unwrap_or(file)
                .display()
                .to_string();
            if vfy::vfy_termination(&mut totals, 3, false, diag.span.line as u64, 0, &[], &[])
                .unwrap()
                == 6
            {
                at = line(33, &at, &diag.span.to_string(), 0, 0)
            }
            warnings.push(render(34, &totals, &at, &owner, &diag.message, "", 0, 0))
        }
    }
    let summary = join(2, kinds.into_iter().map(|(k, n)| line(35, k, "", n, 0)));
    let coverage = line(36, &summary, &join(3, sections.into_iter()), 0, 0);
    match vfy::vfy_termination(&mut totals, 4, false, warnings.len() as u64, 0, &[], &[]).unwrap() {
        7 => Claim::unknown(
            Fact::Termination,
            join(3, warnings.into_iter()),
            line(37, &meter, &coverage, 0, 0),
        ),
        k @ (8 | 9) => {
            let basis = render(k + 30, &totals, "", "", "", "", 0, 0);
            Claim::held(
                Fact::Termination,
                Evidence::Checked(Validation::termination()),
                render(40, &totals, &meter, &basis, &coverage, "", 0, 0),
                vec![msg(41)],
            )
        }
        _ => unreachable!(),
    }
}
