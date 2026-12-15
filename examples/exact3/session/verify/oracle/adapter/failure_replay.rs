use crate::api::{Counterexample, Replayed};
use crate::{facts, replay, walk};
use exact_engine_api::{Call, CapabilityInfo, Work};
use exact_session::api::{Answer, Op, Range};
use exact_session::test_driver::{self, Failure};
use exact_session::Carrying;
use std::path::Path;

pub struct Candidate {
    pub target: crate::failure_view::Target,
    pub path: Vec<walk::Input>,
    pub base: u64,
    pub key: u64,
    pub kind: Failure,
    pub work: Work<CapabilityInfo>,
}
fn action(op: u32, ok: bool, tail: bool, n: u64, key: u64) -> u32 {
    vfy::vfy_admit(op, ok, tail, n, key).unwrap()
}
fn render(op: u32, a: &str, b: &str, c: &str, d: &str, n: u64) -> String {
    let mut buf = vec![0; 128 + 12 * a.len() + b.len() + c.len() + d.len()];
    let len = vfy::vfy_witness_text(
        op,
        a.as_bytes(),
        b.as_bytes(),
        c.as_bytes(),
        d.as_bytes(),
        n,
        &mut buf,
    )
    .unwrap();
    assert!(len > 0 && len <= buf.len() as u64);
    buf.truncate(len as usize);
    String::from_utf8(buf).unwrap()
}
fn check(op: u32) -> Result<(), String> {
    match op {
        1 | 7 => Ok(()),
        _ => Err(render(op, "", "", "", "", 0)),
    }
}
fn source(steps: &[String], injection: &str, quoted: &str) -> String {
    let mut data = vec![];
    for (i, s) in steps.iter().enumerate() {
        let offset = data.len();
        data.resize(offset + 128 + s.len() + injection.len() + quoted.len(), 0);
        let n = vfy::vfy_contract(
            i as u64,
            steps.len() as u64,
            s.as_bytes(),
            injection.as_bytes(),
            quoted.as_bytes(),
            &mut data[offset..],
        )
        .unwrap();
        assert!(n > 0 && offset + n as usize <= data.len());
        data.truncate(offset + n as usize)
    }
    String::from_utf8(data).unwrap()
}
impl Candidate {
    pub fn call(call: &Call<CapabilityInfo>) -> Work<CapabilityInfo> {
        let flags = action(0, false, false, 0, 0);
        Work {
            capability: call.capability.clone(),
            target: call.target.clone(),
            method: render(flags & 255, "", "", "", "", 0),
            url: call.source.clone(),
            headers: vec![],
            body: call.args.clone(),
            forced: flags & 256 != 0,
            cacheable: flags & 512 != 0,
        }
    }
    pub fn detail(&self) -> String {
        let k = match self.kind {
            Failure::Fetch(k) => format!("{k:?}"),
            Failure::Call(k) => format!("{k:?}"),
        };
        render(
            17,
            &self.work.method,
            &self.work.url,
            &self.work.target,
            &k,
            0,
        )
    }
    pub fn reproduce(
        &self,
        replay: facts::Replay<'_>,
        app: &Path,
        carrying: Carrying,
        ctx: &walk::Context<'_>,
        written: Failure,
    ) -> Result<Replayed, String> {
        self.reproduce_observed(replay, app, carrying, ctx, written, |_| Ok(()))
    }
    pub(crate) fn reproduce_observed(
        &self,
        replay: facts::Replay<'_>,
        app: &Path,
        carrying: Carrying,
        ctx: &walk::Context<'_>,
        written: Failure,
        read: impl FnOnce(&exact_session::client::Client) -> Result<(), String>,
    ) -> Result<Replayed, String> {
        let witness = crate::failure_view::witness(ctx.plan, self.target);
        check(action(
            1,
            witness.is_some(),
            matches!(self.target, crate::failure_view::Target::Tail(_)),
            0,
            0,
        ))?;
        let witness = witness.unwrap();
        let base = replay(&self.path, false)?;
        check(action(2, false, false, self.base, base.key))?;
        let steps = replay::test_steps(&base.inputs)?;
        check(action(3, false, false, steps.len() as u64, 0))?;
        let injection = written
            .step(self.work.url.clone())
            .failure_line()
            .expect("the failure has a test word");
        let source = source(&steps, &injection, &replay::quote(&witness));
        let mode = test_driver::CompileMode::Verification;
        let tests = test_driver::parse(app, &source, mode)?;
        check(action(4, false, false, tests.len() as u64, 0))?;
        test_driver::run(app, carrying, &tests[0], mode, |client, result| {
            let n = result.hits.len() as u64;
            match action(5, false, false, result.failures.len() as u64, n) {
                1 => (),
                9 => {
                    let why = result
                        .failures
                        .iter()
                        .cloned()
                        .reduce(|a, b| render(19, &a, &b, "", "", 0))
                        .unwrap();
                    return Err(render(9, &why, "", "", "", 0));
                }
                10 => return Err(render(10, "", "", "", "", n)),
                _ => unreachable!(),
            }
            let hit = &result.hits[0];
            let op = action(
                6,
                hit.reply == self.kind.reply(&self.work.url),
                crate::requests::same_work(&hit.work, &self.work),
                hit.work.capability.ticket,
                self.work.capability.ticket,
            );
            if op == 11 {
                return Err(render(11, &format!("{:?}", hit.reply), "", "", "", 0));
            }
            check(op)?;
            let missing = render(18, &witness, "", "", "", 0);
            check(action(
                7,
                result.assertions.first() == Some(&missing),
                false,
                result.assertions.len() as u64,
                0,
            ))?;
            let turns = client.call(Op::Turns(0)).map_err(|e| e.message)?;
            let refused =
                matches!(&turns,Answer::Turns(t) if t.iter().any(crate::requests::refused_unspent));
            check(action(8, matches!(turns, Answer::Turns(_)), refused, 0, 0))?;
            read(client)?;
            let observed = replay::observe(client, ctx.router)?;
            let checkpoint = client.checkpoint();
            let record = client
                .call(Op::Record(Range::Since(None)))
                .map_err(|e| e.message)?;
            check(action(9, matches!(record, Answer::Record(_)), false, 0, 0))?;
            let Answer::Record(record) = record else {
                unreachable!()
            };
            let inputs: Vec<_> = record.into_iter().map(|r| r.input.to_string()).collect();
            Counterexample {
                inputs: inputs.clone(),
            }
            .replayed(self.key, observed.key, checkpoint.clone(), inputs.clone())?
            .with_test_contract(source, &inputs, &checkpoint)
        })
        .map(|(value, _)| value)
    }
}
