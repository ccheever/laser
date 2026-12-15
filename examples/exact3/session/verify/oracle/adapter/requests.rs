// In the failure world, one live HTTP release receives a failure at the end of its turn.
use crate::api::{Claim, Evidence, Fact};
use crate::failure_replay::Candidate;
use crate::world::{Released, World};
use crate::{facts, walk, Seed};
use exact_engine_api::{CallFailureKind, Cause, Engine, FailureKind, Ticket, Turn, Verdict, Work};
use exact_session::test_driver::Failure;
use exact_session::{Carries, Carrying, Provenance, Resolved};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

pub use crate::failure_view::{failure_read, Target};

#[derive(Default)]
pub struct Checks {
    requests: u64,
    outcomes: u64,
    cancelled: u64,
    candidates: Vec<Candidate>,
    seed: Option<Seed>,
    gap: Option<String>,
    app: crate::call_failures::Checks,
    #[cfg(test)]
    forks: u64,
    #[cfg(test)]
    replayed_inputs: u64,
    #[cfg(test)]
    extra_witness: bool,
}

fn text(op: u32, x: &str, y: &str, a: u64, b: u64, c: u64) -> String {
    let mut out = vec![0; 256 + x.len() + y.len()];
    let n = vfy::vfy_request_text(op, x.as_bytes(), y.as_bytes(), a, b, c, &mut out).unwrap();
    assert!(n > 0 && n <= out.len() as u64);
    out.truncate(n as usize);
    String::from_utf8(out).unwrap()
}
fn label(op: u32, x: &str) -> String {
    text(op, x, "", 0, 0, 0)
}
fn refusal(turn: &Turn, ticket: Option<Ticket>) -> bool {
    let delivered = match turn.cause {
        Cause::Deliver(t) => Some(t),
        _ => None,
    };
    vfy::vfy_refused(
        turn.verdict == Verdict::Accepted,
        delivered.is_some(),
        turn.verdict.delivered(),
        ticket.is_none(),
        delivered.unwrap_or_default(),
        ticket.unwrap_or_default(),
    )
    .unwrap()
}
pub(crate) fn refused_after_delivery(turn: &Turn, ticket: Ticket) -> bool {
    refusal(turn, Some(ticket))
}
pub(crate) fn refused_unspent(turn: &Turn) -> bool {
    refusal(turn, None)
}
pub(crate) fn same_work<A, B>(a: &Work<A>, b: &Work<B>) -> bool {
    let same = |x: &[u8], y: &[u8], m, n| vfy::vfy_work_field(x, y, m, n).unwrap();
    let pair = |x: &str, y: &str| same(x.as_bytes(), y.as_bytes(), 0, 0);
    same(
        a.url.as_bytes(),
        b.url.as_bytes(),
        a.headers.len() as u64,
        b.headers.len() as u64,
    ) && pair(&a.method, &b.method)
        && pair(&a.target, &b.target)
        && a.headers
            .iter()
            .zip(&b.headers)
            .all(|((m, n), (p, q))| pair(m, p) && pair(n, q))
        && same(&a.body, &b.body, a.forced as u64, b.forced as u64)
}
fn kind(n: u32) -> Failure {
    use CallFailureKind::*;
    use FailureKind::*;
    match n {
        11 => Failure::Fetch(Network),
        12 => Failure::Fetch(Timeout),
        13 => Failure::Fetch(Refused),
        14 => Failure::Fetch(Status),
        15 => Failure::Fetch(Decode),
        16 => Failure::Call(UnknownSource),
        17 => Failure::Call(BadArguments),
        18 => Failure::Call(Unavailable),
        _ => unreachable!(),
    }
}
fn tag(f: Failure) -> u64 {
    match f {
        Failure::Fetch(FailureKind::Network) => 11,
        Failure::Fetch(FailureKind::Timeout) => 12,
        Failure::Fetch(FailureKind::Refused) => 13,
        Failure::Fetch(FailureKind::Status) => 14,
        Failure::Fetch(FailureKind::Decode) => 15,
        Failure::Call(CallFailureKind::UnknownSource) => 16,
        Failure::Call(CallFailureKind::BadArguments) => 17,
        Failure::Call(CallFailureKind::Unavailable) => 18,
    }
}
fn claim_op(op: u32, a: bool, b: bool, n: u64) -> u32 {
    vfy::vfy_request_claim(op, a, b, n, &[]).unwrap()
}
fn join(values: &[String]) -> String {
    values
        .iter()
        .cloned()
        .reduce(|a, b| text(21, &a, &b, 0, 0, 0))
        .unwrap_or_default()
}
fn insert(gaps: &mut Vec<String>, why: String) {
    for (i, s) in gaps.iter().enumerate() {
        match vfy::vfy_reason_order(why.as_bytes(), s.as_bytes()).unwrap() {
            0 => return gaps.insert(i, why),
            1 => return,
            2 => (),
            _ => unreachable!(),
        }
    }
    gaps.push(why)
}
impl Checks {
    pub fn check<E, M>(
        &mut self,
        seen: &walk::Seen,
        released: &Released<E::Capability>,
        make: &M,
        world: &mut World,
        ctx: &walk::Context<'_>,
        seed: Option<Seed>,
    ) where
        E: Engine + Carries + Resolved + Provenance + walk::Inspect,
        M: Fn() -> Result<E, String>,
    {
        #[cfg(test)]
        {
            self.extra_witness = seed == Some(Seed::RequestExtraWitness);
        }
        self.seed = seed;
        self.app
            .check(seen, &released.calls, make, world, ctx, seed);
        #[cfg(test)]
        let (extra, forks, inputs) = (
            seed == Some(Seed::RequestExtraFailure),
            self.forks,
            self.replayed_inputs,
        );
        #[cfg(not(test))]
        let (extra, forks, inputs) = (false, 0, 0);
        let mut counts = [self.requests, self.outcomes, self.cancelled, forks, inputs];
        let mut step = |op, a, b, n| vfy::vfy_request(&mut counts, op, a, b, n).unwrap();
        for ticket in &released.latest {
            let request = released.pending.get(ticket);
            match step(0, request.is_some(), false, 0) {
                1 => continue,
                2 => (),
                _ => unreachable!(),
            }
            let request = request.unwrap();
            let target = Target::of(ctx.plan, &request.target);
            match step(1, target.is_some(), self.gap.is_some(), 0) {
                1 => continue,
                2 => (),
                3 => {
                    self.gap = Some(label(1, &request.target));
                    continue;
                }
                _ => unreachable!(),
            }
            let target = target.unwrap();
            for i in 0.. {
                let id = step(2, extra, false, i);
                if id == 1 {
                    break;
                }
                let failure = kind(id);
                let Failure::Fetch(k) = failure else {
                    unreachable!()
                };
                let name = text(
                    2,
                    &format!("{k:?}"),
                    &facts::joined(&seen.path),
                    *ticket,
                    0,
                    0,
                );
                let old = ctx.journal.panicked(&name);
                let settled = match step(7, old.is_some(), false, 0) {
                    7 => Err(label(6, &old.unwrap())),
                    2 => {
                        ctx.journal.fork(&name);
                        let result = catch_unwind(AssertUnwindSafe(
                            || -> Result<Option<(Target, u64)>, String> {
                                let mut fork = make()?;
                                assert_eq!(step(3, false, false, seen.path.len() as u64), 2);
                                let mut replayed = walk::drive(&mut fork, world, &seen.path)??;
                                let work = replayed.pending.remove(ticket);
                                match step(
                                    4,
                                    work.is_some(),
                                    work.as_ref().is_some_and(|w| same_work(request, w)),
                                    0,
                                ) {
                                    4 => return Err(label(3, "")),
                                    5 => return Err(label(4, "")),
                                    2 => (),
                                    _ => unreachable!(),
                                }
                                let work = work.unwrap();
                                let target = target.at_release(&fork, &work.target);
                                let before = fork.turns(0).len() as u64;
                                let verdict =
                                    fork.deliver(&work.capability, failure.reply(&work.url));
                                replayed.latest.clear();
                                world.settle(&mut fork, &mut replayed)?;
                                let refused = fork
                                    .turns(before)
                                    .iter()
                                    .any(|t| refused_after_delivery(t, *ticket));
                                match step(5, verdict.delivered(), refused, 0) {
                                    6 => return Err(label(5, &format!("{verdict:?}"))),
                                    2 => (),
                                    _ => unreachable!(),
                                }
                                if step(6, seed == Some(Seed::RequestSkipsPresentation), false, 0)
                                    == 1
                                {
                                    return Ok(None);
                                }
                                if step(6, false, fork.failure_read(target, ctx.schema)?, 0) == 1 {
                                    return Ok(None);
                                }
                                Ok(Some((
                                    target,
                                    walk::observe(&mut fork, replayed.key(), ctx)?.key,
                                )))
                            },
                        ));
                        ctx.journal.done();
                        result.unwrap_or_else(|_| Err(label(7, "")))
                    }
                    _ => unreachable!(),
                };
                if matches!(settled, Ok(None)) {
                    continue;
                }
                match (step(8, settled.is_ok(), self.gap.is_some(), 0), settled) {
                    (8, Ok(Some((failed, key)))) => {
                        let Work {
                            capability,
                            target,
                            method,
                            url,
                            headers,
                            body,
                            forced,
                            cacheable,
                        } = request.clone();
                        self.candidates.push(Candidate {
                            target: failed,
                            path: seen.path.clone(),
                            base: seen.observed.key,
                            key,
                            kind: failure,
                            work: Work {
                                capability: E::info(&capability),
                                target,
                                method,
                                url,
                                headers,
                                body,
                                forced,
                                cacheable,
                            },
                        });
                    }
                    (9, Err(why)) => self.gap = Some(text(8, &name, &why, 0, 0, 0)),
                    (1, _) => (),
                    _ => unreachable!(),
                }
            }
        }
        [self.requests, self.outcomes, self.cancelled, _, _] = counts;
        #[cfg(test)]
        {
            self.forks = counts[3];
            self.replayed_inputs = counts[4];
        }
    }
    pub fn claim(
        &self,
        walk: &walk::Walk,
        replay: facts::Replay<'_>,
        app: &Path,
        carrying: Carrying,
        ctx: &walk::Context<'_>,
        calls: bool,
    ) -> Claim {
        let mut walked = walk.walked.clone();
        walked.varied.push(label(9, ""));
        walked
            .fixed
            .retain(|s| vfy::vfy_request_claim(0, false, false, 0, s.as_bytes()).unwrap() == 2);
        walked.fixed.push(label(10, ""));
        let mut coverage = text(11, "", "", self.outcomes, self.requests, self.cancelled);
        if claim_op(5, calls, false, 0) == 8 {
            walked.varied.push(label(12, ""));
            walked.fixed.push(label(13, ""));
            coverage += &text(
                14,
                "",
                "",
                self.app.outcomes,
                self.app.releases,
                self.app.cancelled,
            )
        }
        let evidence = Evidence::of(walked);
        let mut obligations = vec![];
        if claim_op(6, !walk.scene_limits.is_empty(), false, 0) == 10 {
            obligations.push(label(15, ""))
        }
        let gaps = || self.gap.iter().chain(&self.app.gap);
        let limits: Vec<_> = gaps().map(|s| label(16, s)).collect();
        let mut reasons = vec![];
        #[cfg(test)]
        let extra = self.extra_witness;
        #[cfg(not(test))]
        let extra = false;
        let repeat = claim_op(1, extra, false, 0);
        let candidates = self
            .candidates
            .iter()
            .chain(&self.app.candidates)
            .flat_map(|f| std::iter::repeat_n(f, repeat as usize));
        for f in candidates {
            let written = kind(claim_op(
                2,
                self.seed == Some(Seed::RequestWrongFailureWord),
                false,
                tag(f.kind),
            ));
            let detail = text(17, &f.detail(), &coverage, 0, 0, 0);
            let result = f.reproduce(replay, app, carrying.clone(), ctx, written);
            let op = claim_op(
                3,
                result.is_ok(),
                self.seed == Some(Seed::RequestStopsAtFirstFailure),
                0,
            );
            match (op, result) {
                (3, Ok(test)) => {
                    return Claim::refuted(Fact::Requests, evidence, test, detail, limits)
                }
                (4 | 5, Err(why)) => {
                    insert(&mut reasons, why);
                    if op == 4 {
                        break;
                    }
                }
                _ => unreachable!(),
            }
        }
        if claim_op(7, !reasons.is_empty(), false, 0) == 12 {
            obligations.push(label(18, &join(&reasons)));
            coverage += &label(19, "");
        }
        for why in gaps() {
            obligations.push(label(20, why))
        }
        match claim_op(4, !obligations.is_empty(), false, 0) {
            6 => Claim::unknown(Fact::Requests, join(&obligations), coverage).assuming(&limits),
            7 => Claim::held(Fact::Requests, evidence, coverage, vec![]),
            _ => unreachable!(),
        }
    }
}
#[cfg(test)]
#[path = "requests_tests.rs"]
mod tests;
