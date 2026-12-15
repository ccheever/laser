use crate::api::{Claim, Evidence, Fact, Walked};
use crate::world::{Released, World};
use crate::{facts, replay, walk, Options, Seed};
use exact_engine_api::{Engine, Event, FailureKind, Reply, Verdict, Work};
use exact_plan::{Plan, TypeKind, TypesId};
use exact_session::api::{Answer, Op};
use exact_session::{Carries, Carrying, Provenance, Resolved};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

#[derive(Default)]
pub struct Checks {
    late: u64,
    duplicates: u64,
    pairs: u64,
    retired: u64,
    gaps: Option<String>,
    violation: Option<String>,
    root: Vec<(u64, String, String, String)>,
    restart: Option<Restart>,
    pub(crate) app: crate::call_ordering::Checks,
    #[cfg(test)]
    forks: u64,
    #[cfg(test)]
    arrivals: u64,
}

struct Restart {
    older: String,
    newer: String,
    ticket: u64,
    target: String,
}

pub(crate) enum Fault {
    Gap(String),
    Landed(String),
}

impl From<String> for Fault {
    fn from(value: String) -> Self {
        Self::Gap(value)
    }
}

fn render(job: &[u64], op: u32, n: u64, x: &str, y: &str, z: &str, u: &str) -> String {
    let mut dst = vec![0; 320 + x.len() + y.len() + z.len() + u.len()];
    let n = vfy::vfy_result_text(
        op,
        job,
        x.as_bytes(),
        y.as_bytes(),
        z.as_bytes(),
        u.as_bytes(),
        n,
        &mut dst,
    )
    .unwrap();
    assert!(n > 0 && n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn msg(op: u32, n: u64, x: &str, y: &str) -> String {
    render(&[0; 4], op, n, x, y, "", "")
}
fn line(op: u32, x: &str) -> String {
    msg(op, 0, x, "")
}
fn event(op: u32, a: bool, b: bool, c: bool, n: u64, m: u64) -> u32 {
    vfy::vfy_results(&mut [0; 6], op, a, b, c, n, m).unwrap()
}
fn policy(op: u32, a: bool, b: bool, c: bool) -> u32 {
    vfy::vfy_result_claim(op, 0, a, b, c).unwrap()
}
fn select(op: u32, x: &str, y: &str, n: u64, m: u64) -> u32 {
    vfy::vfy_packet(op, x.as_bytes(), y.as_bytes(), n, m).unwrap()
}
pub(crate) fn retired_verdict(verdict: Verdict) -> bool {
    let tag = match verdict {
        Verdict::Cancelled => 1,
        Verdict::Consumed => 2,
        Verdict::UnknownCapability => 3,
        Verdict::WrongSession => 4,
        Verdict::StaleGeneration => 5,
        _ => 0,
    };
    event(12, false, false, false, tag, 0) == 20
}
impl Checks {
    fn step(&mut self, op: u32, a: bool, b: bool, c: bool, n: u64, m: u64) -> u32 {
        #[cfg(test)]
        let (forks, arrivals) = (self.forks, self.arrivals);
        #[cfg(not(test))]
        let (forks, arrivals) = (0, 0);
        let mut job = [
            self.late,
            self.duplicates,
            self.pairs,
            self.retired,
            forks,
            arrivals,
        ];
        let result = vfy::vfy_results(&mut job, op, a, b, c, n, m).unwrap();
        [self.late, self.duplicates, self.pairs, self.retired, _, _] = job;
        #[cfg(test)]
        {
            self.forks = job[4];
            self.arrivals = job[5];
        }
        result
    }
    pub fn check<E, M>(
        &mut self,
        seen: &walk::Seen,
        work: &Released<E::Capability>,
        make: &M,
        world: &mut World,
        ctx: &walk::Context<'_>,
        options: &Options,
    ) where
        E: Engine + Carries + Resolved + Provenance + walk::Inspect,
        M: Fn() -> Result<E, String>,
    {
        self.app.check(seen, &work.calls, make, world, ctx, options);
        #[cfg(test)]
        let extra = options.seed == Some(Seed::ResultExtraArrival);
        #[cfg(not(test))]
        let extra = false;
        for &ticket in &work.latest {
            let newer = work.get(ticket);
            let action = self.step(
                0,
                newer.is_some(),
                self.restart.is_some(),
                work.pending.contains_key(&ticket),
                seen.path.len() as u64,
                0,
            );
            if action == 2 {
                continue;
            }
            let newer = newer.unwrap();
            if action == 3 {
                let mut found = false;
                for (t, target, url, path) in &self.root {
                    let same = select(3, target, &newer.target, *t, ticket) == 1;
                    match vfy::vfy_order_root(
                        same,
                        url.as_bytes(),
                        seen.observed.url.as_bytes(),
                        path.as_bytes(),
                        newer.url.as_bytes(),
                    )
                    .unwrap()
                    {
                        1 => continue,
                        2 => (),
                        3 => {
                            self.restart = Some(Restart {
                                older: url.clone(),
                                newer: seen.observed.url.clone(),
                                ticket,
                                target: newer.target.clone(),
                            })
                        }
                        _ => unreachable!(),
                    }
                    found = true;
                    break;
                }
                if !found {
                    self.root.push((
                        ticket,
                        newer.target.clone(),
                        seen.observed.url.clone(),
                        newer.url.clone(),
                    ))
                }
            }
            let name = msg(1, ticket, &facts::joined(&seen.path), "");
            let old = ctx.journal.panicked(&name);
            let action = self.step(1, old.is_some(), false, false, 0, 0);
            let run = || -> Result<(), Fault> {
                let mut engine = make()?;
                let op = self.step(
                    2,
                    false,
                    false,
                    false,
                    seen.path.len() as u64,
                    options.depth.into(),
                );
                let mut released = walk::drive(&mut engine, world, &seen.path)??;
                if op == 5 {
                    let v = walk::post(&mut engine, Event::Clock { by_ms: Some(0.) });
                    self.step(3, v == Verdict::Accepted, false, false, 0, 0);
                    world.settle(&mut engine, &mut released)?;
                }
                let older = work
                    .earlier
                    .get(&ticket)
                    .and_then(|id| work.get(*id).map(|w| (*id, w)));
                for index in 0..4 {
                    let op = self.step(
                        4,
                        options.seed == Some(Seed::ResultRedirectsDuplicate),
                        extra,
                        older.is_some(),
                        index,
                        0,
                    );
                    let (id, w, redirect) = match op {
                        2 => continue,
                        6 => (ticket, newer, None),
                        7 => (ticket, newer, released.pending.keys().next().copied()),
                        8 => {
                            let (t, w) = older.unwrap();
                            (t, w, None)
                        }
                        _ => unreachable!(),
                    };
                    self.arrive(
                        &mut engine,
                        world,
                        &mut released,
                        id,
                        (redirect, packet(ctx.plan, w, op == 8)),
                        ctx,
                    )?;
                }
                Ok(())
            };
            let result = match action {
                4 => Err(Fault::Gap(line(2, &old.unwrap()))),
                1 => {
                    ctx.journal.fork(&name);
                    let reply = catch_unwind(AssertUnwindSafe(run));
                    ctx.journal.done();
                    reply.unwrap_or_else(|_| Err(Fault::Gap(line(3, ""))))
                }
                _ => unreachable!(),
            };
            if let Err(f) = result {
                let (kind, why) = match f {
                    Fault::Gap(s) => (1, s),
                    Fault::Landed(s) => (2, s),
                };
                match self.step(
                    5,
                    self.gaps.is_some(),
                    self.violation.is_some(),
                    false,
                    kind,
                    0,
                ) {
                    9 => self.gaps = Some(msg(4, 0, &name, &why)),
                    10 => self.violation = Some(msg(4, 0, &name, &why)),
                    1 => (),
                    _ => unreachable!(),
                }
            }
        }
    }
    fn arrive<E>(
        &mut self,
        engine: &mut E,
        world: &mut World,
        work: &mut Released<E::Capability>,
        ticket: u64,
        (redirect, packet): (Option<u64>, Reply),
        ctx: &walk::Context<'_>,
    ) -> Result<(), Fault>
    where
        E: Engine + Carries + Resolved + Provenance + walk::Inspect,
    {
        let live = work.pending.contains_key(&ticket);
        let retired = work.retired.contains_key(&ticket);
        let request = work.get(redirect.unwrap_or(ticket));
        let before = match self.step(6, request.is_some(), live, false, 0, 0) {
            11 => return Err(Fault::Gap(msg(5, ticket, "", ""))),
            12 => Some(walk::observe(engine, work.key(), ctx)?.key),
            1 => None,
            _ => unreachable!(),
        };
        let before_turns = engine.turns(0).len() as u64;
        let verdict = engine.deliver(&request.unwrap().capability, packet);
        if self.step(7, live, verdict.delivered(), false, 0, 0) == 13 {
            let completed = work.pending.remove(&ticket);
            if self.step(8, completed.is_some(), false, false, 0, 0) == 14 {
                return Err(Fault::Gap(msg(6, ticket, "", "")));
            }
            work.retired.insert(ticket, completed.unwrap());
        }
        world.settle(engine, work)?;
        match self.step(9, before.is_some(), verdict.delivered(), false, 0, 0) {
            15 => {
                let after = walk::observe(engine, work.key(), ctx)?.key;
                let effects = engine.turns(before_turns).into_iter().any(|t| {
                    event(
                        13,
                        !t.writes.is_empty(),
                        !t.released.is_empty(),
                        !t.cancelled.is_empty(),
                        0,
                        0,
                    ) == 21
                });
                let op = self.step(
                    10,
                    verdict.delivered(),
                    effects,
                    redirect.is_some(),
                    before.unwrap(),
                    after,
                );
                if matches!(op, 17 | 18) {
                    return Err(Fault::Landed(msg(
                        op - 9,
                        ticket,
                        &format!("{verdict:?}"),
                        "",
                    )));
                }
                if self.step(11, retired, retired_verdict(verdict.clone()), false, 0, 0) == 19 {
                    return Err(Fault::Gap(msg(10, ticket, &format!("{verdict:?}"), "")));
                }
            }
            16 => return Err(Fault::Gap(msg(7, ticket, &format!("{verdict:?}"), ""))),
            1 => (),
            _ => unreachable!(),
        }
        Ok(())
    }
    pub fn claim(
        &self,
        walked: &Walked,
        app: &Path,
        carrying: Carrying,
        ctx: &walk::Context<'_>,
        calls: bool,
    ) -> Claim {
        let mut walked = walked.clone();
        walked.fixed.retain(|s| select(5, s, "", 0, 0) == 1);
        walked.fixed.push(line(11, ""));
        walked.varied.push(line(12, ""));
        let mut detail = render(
            &[self.late, self.duplicates, self.pairs, self.retired],
            13,
            0,
            "",
            "",
            "",
            "",
        );
        if policy(4, calls, false, false) == 19 {
            walked.varied.push(line(14, ""));
            walked.fixed.push(line(15, ""));
            detail = msg(16, 0, &detail, &self.app.coverage())
        }
        let flags = [
            self.violation.is_some(),
            self.restart.is_some(),
            self.gaps.is_some(),
            self.app.violation.is_some(),
            self.app.restore.is_some(),
            self.app.gap.is_some(),
        ];
        let mut mask = flags
            .iter()
            .enumerate()
            .fold(0, |m, (i, f)| m | ((*f as u32) << i));
        let unknown = |reason, detail| Claim::unknown(Fact::SingleResults, reason, detail);
        loop {
            match vfy::vfy_result_claim(0, mask, false, false, false).unwrap() {
                1 => {
                    return unknown(
                        line(17, ""),
                        msg(16, 0, self.violation.as_ref().unwrap(), &detail),
                    )
                }
                2 => {
                    let result = self
                        .restart
                        .as_ref()
                        .unwrap()
                        .replay(app, carrying.clone(), ctx);
                    match (
                        policy(1, result.is_ok(), matches!(result, Ok(Some(_))), false),
                        result,
                    ) {
                        (8, Err(why)) => return unknown(line(19, &why), detail),
                        (9, Ok(Some(why))) => {
                            return unknown(line(18, ""), msg(16, 0, &why, &detail))
                        }
                        (10, _) => {
                            detail += &line(20, "");
                            walked.fixed.push(line(21, ""));
                            mask &= !2
                        }
                        _ => unreachable!(),
                    }
                }
                3 => return unknown(line(22, self.gaps.as_ref().unwrap()), detail),
                4 => {
                    return unknown(
                        line(23, ""),
                        msg(16, 0, self.app.violation.as_ref().unwrap(), &detail),
                    )
                }
                5 => {
                    return unknown(
                        line(24, ""),
                        msg(16, 0, self.app.restore.as_ref().unwrap(), &detail),
                    )
                }
                6 => return unknown(line(25, self.app.gap.as_ref().unwrap()), detail),
                7 => return Claim::held(Fact::SingleResults, Evidence::of(walked), detail, vec![]),
                _ => unreachable!(),
            }
        }
    }
}
struct Sample {
    job: [u64; 2],
    bytes: Vec<u8>,
    earlier: bool,
}
impl Sample {
    fn emit(&mut self, tag: u32, name: Option<&str>) -> Option<i64> {
        let start = self.job;
        loop {
            let result = vfy::vfy_sample(
                &mut self.job,
                tag,
                self.earlier,
                name.is_some(),
                name.unwrap_or_default().as_bytes(),
                &mut self.bytes,
            )
            .unwrap();
            match result {
                -2 => return None,
                -1 => {
                    self.job = start;
                    self.bytes.resize(self.bytes.len() * 2, 0)
                }
                _ => return Some(result),
            }
        }
    }
    fn visit(&mut self, plan: &Plan, ty: TypesId) -> Option<()> {
        let row = plan.type_(ty);
        let tag = match row.kind {
            TypeKind::Number => 1,
            TypeKind::Bool => 2,
            TypeKind::String => 3,
            TypeKind::Unit => 4,
            TypeKind::Option => 5,
            TypeKind::List => 6,
            TypeKind::Record => 7,
        };
        let first = row
            .fields
            .iter()
            .next()
            .map(|i| plan.str(plan.field(i).name));
        match self.emit(tag, first)? {
            1 => (),
            2 => {
                self.visit(plan, row.elem?)?;
                self.emit(10, None)?;
            }
            3 => {
                let mut sorted: Vec<(&str, TypesId)> = vec![];
                'fields: for id in row.fields.iter() {
                    let field = plan.field(id);
                    let key = plan.str(field.name);
                    for (i, (old, _)) in sorted.iter().enumerate() {
                        match select(2, key, old, 0, 0) {
                            3 => {
                                sorted.insert(i, (key, field.ty));
                                continue 'fields;
                            }
                            4 => {
                                sorted[i] = (key, field.ty);
                                continue 'fields;
                            }
                            5 => (),
                            _ => unreachable!(),
                        }
                    }
                    sorted.push((key, field.ty));
                }
                for (i, (name, ty)) in sorted.into_iter().enumerate() {
                    if i > 0 {
                        self.emit(9, None)?;
                    }
                    self.emit(8, Some(name))?;
                    self.visit(plan, ty)?;
                }
                self.emit(11, None)?;
            }
            _ => unreachable!(),
        }
        Some(())
    }
}
fn packet<C>(plan: &Plan, work: &Work<C>, earlier: bool) -> Reply {
    let build = || {
        let resource = plan
            .resources
            .iter()
            .find(|r| select(0, plan.str(r.name), &work.target, 0, 0) == 1)?;
        let fetch = plan.fetches.iter().find(|f| {
            select(
                0,
                plan.str(plan.source(f.source).name),
                plan.str(resource.source),
                0,
                0,
            ) == 1
        })?;
        if select(1, plan.str(fetch.pointer), plan.str(fetch.body), 0, 0) != 1 {
            return None;
        }
        let mut sample = Sample {
            job: [0; 2],
            bytes: vec![0; 256],
            earlier,
        };
        sample.emit(0, None)?;
        sample.visit(plan, plan.source(fetch.source).ty)?;
        sample.bytes.truncate(sample.job[0] as usize);
        Some(Reply::Response {
            status: select(6, "", "", 0, 0) as _,
            headers: vec![],
            body: sample.bytes,
        })
    };
    build().unwrap_or_else(|| Reply::Failed {
        kind: FailureKind::Refused,
        message: line(if earlier { 26 } else { 27 }, ""),
    })
}
impl Restart {
    fn replay(
        &self,
        app: &Path,
        carrying: Carrying,
        ctx: &walk::Context<'_>,
    ) -> Result<Option<String>, String> {
        let mode = exact_session::test_driver::CompileMode::Verification;
        replay::with_session(app, carrying, (None, mode), |client| {
            let call = |op| client.call(op).map_err(|r| r.message);
            call(Op::Outstanding)?;
            let start = client.checkpoint();
            let open = |url: &str| -> Result<_, String> {
                let ok = matches!(call(Op::Open(url.into()))?, Answer::Opened(Ok(_)));
                if policy(2, ok, true, true) == 11 {
                    return Err(line(28, url));
                }
                let work = match call(Op::TakeWork)? {
                    Answer::Work(w) => Some(w),
                    _ => None,
                };
                if policy(2, true, work.is_some(), true) == 12 {
                    return Err(line(29, ""));
                }
                let value = work.unwrap().into_iter().find(|w| {
                    select(3, &w.target, &self.target, w.capability.ticket, self.ticket) == 1
                });
                if policy(2, true, true, value.is_some()) == 13 {
                    return Err(msg(30, 0, url, &self.target));
                }
                Ok(value.unwrap())
            };
            let older = open(&self.older)?;
            call(Op::Reopen(start))?;
            let newer = open(&self.newer)?;
            if select(4, &older.url, &newer.url, 0, 0) == 2 {
                return Err(line(31, ""));
            }
            let screen = || match call(Op::Screen) {
                Ok(Answer::Screen(v)) => v,
                Ok(other) => Err(line(32, &format!("{other:?}"))),
                Err(why) => Err(why),
            };
            let before = screen();
            let reply = packet(ctx.plan, &older, true);
            let result = call(Op::Answer {
                capability: older.capability,
                reply,
            })?;
            let after = screen();
            let delivered = matches!(&result,Answer::Verdict(v) if v.delivered());
            let pair = before.as_ref().ok().zip(after.as_ref().ok());
            let stale = matches!(result, Answer::Verdict(Verdict::StaleGeneration));
            let changed = match policy(
                3,
                delivered,
                pair.is_some_and(|(x, y)| x != y),
                stale && pair.is_some(),
            ) {
                15 => Some(render(
                    &[0; 4],
                    33,
                    0,
                    &self.older,
                    &self.newer,
                    &format!("{:?}", before.unwrap()),
                    &format!("{:?}", after.unwrap()),
                )),
                16 => Some(msg(34, 0, &self.target, &self.newer)),
                17 => None,
                18 => return Err(line(35, &format!("{result:?}"))),
                _ => unreachable!(),
            };
            Ok((changed, false))
        })
    }
}
#[cfg(test)]
#[path = "results_tests.rs"]
mod tests;
