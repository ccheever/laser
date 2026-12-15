use crate::failure_replay::Candidate;
use crate::requests::{refused_after_delivery, Target};
use crate::walk::{self, Context, Inspect, Seen};
use crate::world::{same_call, CallReleases, World};
use crate::{facts, Seed};
use exact_engine_api::{Call, CallFailureKind, Engine};
use exact_session::test_driver::Failure;
use exact_session::{Carries, Provenance, Resolved};

#[derive(Default)]
pub struct Checks {
    pub releases: u64,
    pub outcomes: u64,
    pub cancelled: u64,
    pub candidates: Vec<Candidate>,
    pub gap: Option<String>,
    #[cfg(test)]
    pub work: (u64, u64, u64),
}

fn text(op: u32, s: &str, t: &str, p: &str, ticket: u64) -> String {
    let mut dst = vec![0; 128 + s.len() + t.len() + p.len()];
    let n = vfy::vfy_call_text(
        op,
        s.as_bytes(),
        t.as_bytes(),
        p.as_bytes(),
        ticket,
        &mut dst,
    )
    .unwrap();
    assert!(n > 0 && n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
impl Checks {
    pub fn check<E, M>(
        &mut self,
        seen: &Seen,
        calls: &CallReleases<E::Capability>,
        make: &M,
        world: &mut World,
        ctx: &Context<'_>,
        seed: Option<Seed>,
    ) where
        E: Engine + Carries + Provenance + Resolved + Inspect,
        M: Fn() -> Result<E, String>,
    {
        #[cfg(test)]
        let extra = seed == Some(Seed::CallExtraFailure);
        #[cfg(not(test))]
        let extra = false;
        #[cfg(test)]
        let (forks, inputs, answers) = self.work;
        #[cfg(not(test))]
        let (forks, inputs, answers) = (0, 0, 0);
        let mut job = [
            self.releases,
            self.outcomes,
            self.cancelled,
            forks,
            inputs,
            answers,
        ];
        let mut step = |e, a, b, c, n| vfy::vfy_call_probe(&mut job, e, a, b, c, n).unwrap();
        for &ticket in &calls.latest {
            match step(
                0,
                seed == Some(Seed::CallSkipsLaterCancelled),
                calls.cancelled.contains(&ticket),
                calls.cancelled_at_release.contains(&ticket),
                0,
            ) {
                1 => continue,
                2 => (),
                _ => unreachable!(),
            }
            let call = &calls.all[&ticket];
            let target = Target::of(ctx.plan, &call.target);
            match step(1, target.is_some(), self.gap.is_some(), false, 0) {
                1 => continue,
                4 => {
                    self.gap = Some(text(4, &call.source, &call.target, "", 0));
                    continue;
                }
                3 => (),
                _ => unreachable!(),
            }
            let target = target.unwrap();
            for i in 0.. {
                let op = step(2, extra, false, false, i);
                let kind = match op {
                    1 => break,
                    5 => CallFailureKind::UnknownSource,
                    6 => CallFailureKind::BadArguments,
                    7 => CallFailureKind::Unavailable,
                    _ => unreachable!(),
                };
                let at = text(
                    op,
                    &call.source,
                    &call.target,
                    &facts::joined(&seen.path),
                    ticket,
                );
                let run = || -> Result<Option<(Target, u64)>, String> {
                    let mut engine = make()?;
                    let mut released = walk::drive_calls(
                        &mut engine,
                        world,
                        &seen.path,
                        CallReleases::stop_at(ticket),
                    )??;
                    let actual = released.calls.all.get(&ticket);
                    let op = step(
                        3,
                        actual.is_some(),
                        actual.is_some_and(|a| same_call(call, a)),
                        released.calls.cancelled.contains(&ticket),
                        seen.path.len() as u64,
                    );
                    match op {
                        8 | 9 => return Err(text(op, "", "", "", 0)),
                        10 => (),
                        _ => unreachable!(),
                    }
                    let actual = actual.unwrap();
                    let target = target.at_release(&engine, &actual.target);
                    let before = engine.turns(0).len() as u64;
                    let verdict =
                        engine.deliver(&actual.capability, Failure::Call(kind).reply(&call.source));
                    world.settle(&mut engine, &mut released)?;
                    #[cfg(test)]
                    let answered = released.calls.answered;
                    #[cfg(not(test))]
                    let answered = 0;
                    let refused = engine
                        .turns(before)
                        .iter()
                        .any(|t| refused_after_delivery(t, ticket));
                    match step(
                        4,
                        verdict.delivered(),
                        refused,
                        seed == Some(Seed::RequestSkipsPresentation),
                        answered,
                    ) {
                        11 => return Err(text(11, &format!("{verdict:?}"), "", "", 0)),
                        1 => return Ok(None),
                        12 => (),
                        _ => unreachable!(),
                    }
                    match step(5, engine.failure_read(target, ctx.schema)?, false, false, 0) {
                        1 => Ok(None),
                        13 => Ok(Some((
                            target,
                            walk::observe(&mut engine, released.key(), ctx)?.key,
                        ))),
                        _ => unreachable!(),
                    }
                };
                let result = ctx.probe(&at, run).and_then(|r| r);
                match (
                    step(
                        6,
                        result.is_ok(),
                        matches!(result, Ok(Some(_))),
                        self.gap.is_some(),
                        0,
                    ),
                    result,
                ) {
                    (1, _) => (),
                    (14, Err(why)) => self.gap = Some(text(14, &at, &why, "", 0)),
                    (15, Ok(Some((failed, key)))) => {
                        let Call {
                            capability,
                            source,
                            target,
                            args,
                        } = call.clone();
                        let work = Candidate::call(&Call {
                            capability: E::info(&capability),
                            source,
                            target,
                            args,
                        });
                        self.candidates.push(Candidate {
                            target: failed,
                            path: seen.path.clone(),
                            base: seen.observed.key,
                            key,
                            kind: Failure::Call(kind),
                            work,
                        });
                    }
                    _ => unreachable!(),
                }
            }
        }
        [self.releases, self.outcomes, self.cancelled, _, _, _] = job;
        #[cfg(test)]
        {
            self.work = (job[3], job[4], job[5]);
        }
    }
}
