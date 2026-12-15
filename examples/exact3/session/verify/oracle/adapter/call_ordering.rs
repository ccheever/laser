use crate::results::{retired_verdict, Fault};
use crate::walk::{self, Context, Inspect, Seen};
use crate::world::{same_call, CallReleases, Released, World};
use crate::{facts, Options, Seed};
use exact_engine_api::{Call, Engine, Event, Reply, Verdict};
use exact_session::{Carries, Provenance, Resolved};

struct Root {
    ticket: u64,
    target: String,
    source: String,
    url: String,
    args: Vec<u8>,
}
#[derive(Default)]
pub struct Checks {
    job: [u64; 10],
    pub violation: Option<String>,
    pub restore: Option<String>,
    pub gap: Option<String>,
    roots: Vec<Root>,
    #[cfg(test)]
    pub work: (u64, u64, u64, u64),
}
fn render(job: &[u64], op: u32, n: u64, x: &str, y: &str, z: &str, u: &str, v: &str) -> String {
    let mut dst = vec![0; 256 + x.len() + y.len() + z.len() + u.len() + v.len()];
    let n = vfy::vfy_order_text(
        op,
        job,
        x.as_bytes(),
        y.as_bytes(),
        z.as_bytes(),
        u.as_bytes(),
        v.as_bytes(),
        n,
        &mut dst,
    )
    .unwrap();
    assert!(n > 0 && n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn label(op: u32, n: u64, x: &str, y: &str) -> String {
    render(&[0; 6], op, n, x, y, "", "", "")
}
fn event(e: u32, a: bool, b: bool, c: bool, n: u64, m: u64) -> u32 {
    vfy::vfy_ordering(&mut [0; 10], e, a, b, c, n, m).unwrap()
}
impl Checks {
    fn step(&mut self, e: u32, a: bool, b: bool, c: bool, n: u64, m: u64) -> u32 {
        let result = vfy::vfy_ordering(&mut self.job, e, a, b, c, n, m).unwrap();
        #[cfg(test)]
        {
            self.work = (self.job[6], self.job[7], self.job[8], self.job[9]);
        }
        result
    }
    pub fn coverage(&self) -> String {
        render(&self.job, 1, 0, "", "", "", "", "")
    }
    fn fault(&mut self, name: &str, fault: Fault) {
        let (kind, why) = match fault {
            Fault::Gap(s) => (1, s),
            Fault::Landed(s) => (2, s),
        };
        match self.step(
            10,
            self.gap.is_some(),
            self.violation.is_some(),
            false,
            kind,
            0,
        ) {
            18 => self.gap = Some(label(18, 0, name, &why)),
            19 => self.violation = Some(label(18, 0, name, &why)),
            1 => (),
            _ => unreachable!(),
        }
    }
    pub fn check<E, M>(
        &mut self,
        seen: &Seen,
        calls: &CallReleases<E::Capability>,
        make: &M,
        world: &mut World,
        ctx: &Context<'_>,
        options: &Options,
    ) where
        E: Engine + Carries + Provenance + Resolved + Inspect,
        M: Fn() -> Result<E, String>,
    {
        #[cfg(test)]
        let (extra, redirect) = (
            options.seed == Some(Seed::ResultExtraArrival),
            options.seed == Some(Seed::ResultRedirectsRetiredCall),
        );
        #[cfg(not(test))]
        let (extra, redirect) = (false, false);
        for &ticket in &calls.latest {
            let call = &calls.all[&ticket];
            let earlier = calls.earlier.get(&ticket).copied();
            let name = render(
                &self.job,
                2,
                ticket,
                &call.source,
                &call.target,
                &facts::joined(&seen.path),
                "",
                "",
            );
            let run = || -> Result<(), Fault> {
                let mut engine = make()?;
                let action = self.step(
                    0,
                    false,
                    false,
                    false,
                    seen.path.len() as u64,
                    options.depth.into(),
                );
                let held = CallReleases::holding(ticket, earlier);
                let mut released = walk::drive_calls(&mut engine, world, &seen.path, held)??;
                if action == 2 {
                    let v = walk::post(&mut engine, Event::Clock { by_ms: Some(0.) });
                    self.step(1, v == Verdict::Accepted, false, false, 0, 0);
                    world.settle(&mut engine, &mut released)?
                }
                let capability = matching(&released.calls, ticket, call)?.capability.clone();
                let reply = world.answer(call)?;
                let mut fork = Arrival {
                    turn: engine.turns(0).len() as u64,
                    engine: &mut engine,
                    world,
                    released: &mut released,
                    ctx,
                    key: None,
                };
                for index in 0..4 {
                    let r = &fork.released.calls;
                    let older = earlier.is_some_and(|id| r.cancelled.contains(&id));
                    let (a, b, c) = match index {
                        0 => (r.cancelled.contains(&ticket), false, false),
                        1 => (
                            false,
                            options.seed == Some(Seed::ResultRedirectsDuplicate),
                            !r.held.is_empty(),
                        ),
                        2 => (extra, false, false),
                        _ => (false, earlier.is_some(), older),
                    };
                    let tag = self.step(3, a, b, c, index, 0);
                    let (id, cap, value, retired) = match tag {
                        1 => continue,
                        4 => (ticket, capability.clone(), reply.clone(), None),
                        5 | 6 => (ticket, capability.clone(), reply.clone(), Some(tag)),
                        7 => (
                            ticket,
                            r.all[r.held.first().unwrap()].capability.clone(),
                            reply.clone(),
                            Some(6),
                        ),
                        8 | 9 => {
                            let id = earlier.unwrap();
                            let old = matching(r, id, &calls.all[&id])?;
                            let value = fork.world.answer(old)?;
                            self.step(16, tag == 9, false, false, 0, 0);
                            (id, old.capability.clone(), value, (tag == 9).then_some(9))
                        }
                        _ => unreachable!(),
                    };
                    self.arrive(&mut fork, id, (&cap, value), retired)?;
                }
                #[cfg(test)]
                let answered = released.calls.answered;
                #[cfg(not(test))]
                let answered = 0;
                self.step(4, false, false, false, answered, 0);
                Ok(())
            };
            if let Err(f) = ctx.probe(&name, run).map_err(Fault::Gap).and_then(|r| r) {
                self.fault(&name, f)
            }
            if self.step(
                11,
                calls.cancelled.contains(&ticket),
                false,
                false,
                seen.path.len() as u64,
                0,
            ) != 20
            {
                continue;
            }
            let mut found = None;
            for (i, r) in self.roots.iter().enumerate() {
                let same = r.ticket == ticket && r.target == call.target && r.source == call.source;
                match vfy::vfy_order_root(
                    same,
                    r.url.as_bytes(),
                    seen.observed.url.as_bytes(),
                    &r.args,
                    &call.args,
                )
                .unwrap()
                {
                    1 => continue,
                    k @ (2 | 3) => {
                        found = Some((i, k));
                        break;
                    }
                    _ => unreachable!(),
                }
            }
            match found {
                None => self.roots.push(Root {
                    ticket,
                    target: call.target.clone(),
                    source: call.source.clone(),
                    url: seen.observed.url.clone(),
                    args: call.args.clone(),
                }),
                Some((i, k)) => {
                    if self.step(12, k == 2, false, false, 0, 0) != 21 {
                        continue;
                    }
                    let r = &self.roots[i];
                    let name = label(19, ticket, &r.url, &seen.observed.url);
                    match ctx
                        .probe(&name, || {
                            restore(&r.url, &r.args, seen, ticket, call, make, world, redirect)
                        })
                        .and_then(|r| r)
                    {
                        Ok(v) => self.restore = v,
                        Err(why) => self.fault(&name, Fault::Gap(why)),
                    }
                }
            }
        }
    }
    fn arrive<E>(
        &mut self,
        fork: &mut Arrival<'_, E>,
        ticket: u64,
        (cap, reply): (&E::Capability, Reply),
        retired: Option<u32>,
    ) -> Result<(), Fault>
    where
        E: Engine + Carries + Provenance + Resolved + Inspect,
    {
        let key = fork.key.take();
        let before = match self.step(5, retired.is_some(), key.is_some(), false, 0, 0) {
            1 => None,
            10 => key,
            11 => Some(walk::observe(fork.engine, fork.released.key(), fork.ctx)?.key),
            _ => unreachable!(),
        };
        let verdict = fork.engine.deliver(cap, reply);
        if self.step(6, retired.is_some(), verdict.delivered(), false, 0, 0) == 12 {
            fork.released.calls.held.remove(&ticket);
        }
        fork.world.settle(fork.engine, fork.released)?;
        let turns = fork.engine.turns(fork.turn);
        fork.turn += turns.len() as u64;
        if let Some((kind, before)) = retired.zip(before) {
            let after = walk::observe(fork.engine, fork.released.key(), fork.ctx)?.key;
            let effects = turns.iter().any(|t| {
                event(
                    7,
                    !t.writes.is_empty(),
                    !t.released.is_empty(),
                    !t.cancelled.is_empty(),
                    0,
                    0,
                ) == 13
            });
            match self.step(
                8,
                verdict.delivered(),
                effects,
                retired_verdict(verdict.clone()),
                before,
                after,
            ) {
                14 => {
                    return Err(Fault::Landed(label(
                        14,
                        ticket,
                        &label(kind, 0, "", ""),
                        &format!("{verdict:?}"),
                    )))
                }
                15 => {
                    return Err(Fault::Gap(label(
                        15,
                        ticket,
                        &label(kind, 0, "", ""),
                        &format!("{verdict:?}"),
                    )))
                }
                16 => fork.key = Some(after),
                _ => unreachable!(),
            }
        } else if self.step(9, verdict.delivered(), false, false, 0, 0) == 17 {
            return Err(Fault::Gap(label(17, 0, "", &format!("{verdict:?}"))));
        }
        Ok(())
    }
}
struct Arrival<'a, E: Engine> {
    engine: &'a mut E,
    world: &'a mut World,
    released: &'a mut Released<E::Capability>,
    ctx: &'a Context<'a>,
    turn: u64,
    key: Option<u64>,
}
fn matching<'a, C>(
    r: &'a CallReleases<C>,
    ticket: u64,
    expected: &Call<C>,
) -> Result<&'a Call<C>, String> {
    let actual = r.all.get(&ticket);
    match event(
        2,
        actual.is_some_and(|a| same_call(a, expected)),
        r.held.contains(&ticket),
        r.cancelled.contains(&ticket),
        0,
        0,
    ) {
        1 => Ok(actual.unwrap()),
        3 => Err(label(3, ticket, "", "")),
        _ => unreachable!(),
    }
}
fn restore<E, M>(
    url: &str,
    args: &[u8],
    seen: &Seen,
    ticket: u64,
    call: &Call<E::Capability>,
    make: &M,
    world: &mut World,
    redirect: bool,
) -> Result<Option<String>, String>
where
    E: Engine + Carries + Provenance,
    M: Fn() -> Result<E, String>,
{
    let mut older = make()?;
    let old = walk::drive_calls(
        &mut older,
        world,
        &[walk::Input::Open(url.into())],
        CallReleases::stop_at(ticket),
    )??;
    let captured = old.calls.all.get(&ticket);
    let same = captured
        .is_some_and(|a| a.args == args && a.source == call.source && a.target == call.target);
    if event(13, same, old.calls.held.contains(&ticket), false, 0, 0) == 22 {
        return Err(label(22, 0, "", ""));
    }
    let captured = captured.unwrap();
    let mut newer = make()?;
    let new = walk::drive_calls(&mut newer, world, &seen.path, CallReleases::stop_at(ticket))??;
    let next = matching(&new.calls, ticket, call)?;
    let cap = match event(14, new.calls.held.contains(&ticket), redirect, false, 0, 0) {
        23 => return Err(label(23, 0, "", "")),
        24 => &next.capability,
        25 => &captured.capability,
        _ => unreachable!(),
    };
    let reply = world.answer(captured)?;
    let before = newer.turns(0).len() as u64;
    let verdict = newer.deliver(cap, reply);
    let turns = newer.turns(before);
    let effects = turns.iter().any(|t| {
        event(
            7,
            !t.writes.is_empty(),
            !t.released.is_empty(),
            !t.cancelled.is_empty(),
            0,
            0,
        ) == 13
    });
    match event(
        15,
        verdict.delivered(),
        effects,
        retired_verdict(verdict.clone()),
        0,
        0,
    ) {
        26 => {
            let writes = turns
                .into_iter()
                .flat_map(|t| t.writes)
                .map(|w| label(28, 0, &w.slot, &w.value))
                .reduce(|x, y| label(29, 0, &x, &y))
                .unwrap_or_default();
            Ok(Some(render(
                &[0; 6],
                26,
                ticket,
                url,
                &seen.observed.url,
                &call.target,
                &format!("{verdict:?}"),
                &writes,
            )))
        }
        1 => Ok(None),
        27 => Err(label(27, 0, &format!("{verdict:?}"), "")),
        _ => unreachable!(),
    }
}
