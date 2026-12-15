use crate::api::{Claim, Evidence, Merge, Outcome, Replayed, Walked};
use crate::child::Journal;
use crate::replay::{fresh, Dir};
use crate::{Built, Options};
use contract_syntax::{Step, TapForm, TestDecl};
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Answered, Event, Question, Verdict};
use exact_session::api::{Answer, Handler, Input, Op, Range};
use exact_session::client::Client;
use exact_session::{Hosts, Started};
use std::path::Path;
use std::time::Instant;

type Request = (String, String, Vec<u8>);
mod json {
    use super::Request;
    pub type Body = Vec<u8>;
    fn loans(n: usize) -> (Vec<u64>, Vec<u8>, Vec<u8>) {
        let mut sizes = [0; 3];
        assert!(vfy::ses_body_storage(n.try_into().unwrap(), &mut sizes).unwrap());
        (
            vec![0; sizes[0] as usize],
            vec![0; sizes[1] as usize],
            vec![0; sizes[2] as usize],
        )
    }
    pub fn parse_expected(body: Option<&str>) -> Result<Option<Body>, String> {
        let x = body.unwrap_or_default().as_bytes();
        let (mut t, mut data, mut dst) = loans(x.len());
        let r = vfy::ses_parse_expected(x, body.is_some(), &mut t, &mut data, &mut dst).unwrap();
        assert!(r >= 0);
        dst.truncate(r as u32 as usize);
        match r >> 32 {
            0 => Ok(body.map(|_| dst)),
            _ => Err(String::from_utf8(dst).unwrap()),
        }
    }
    pub fn matches_request(
        method: &str,
        url: &str,
        value: Option<&Body>,
        issued: &[Request],
    ) -> Result<bool, String> {
        let (m, u, b) = issued
            .first()
            .map(|(m, u, b)| (m.as_bytes(), u.as_bytes(), b.as_slice()))
            .unwrap_or_default();
        let (mut t, mut data, mut dst) = loans(b.len());
        let r = vfy::ses_matches_request(
            method.as_bytes(),
            url.as_bytes(),
            value.map(Vec::as_slice).unwrap_or_default(),
            issued.len() as u64,
            m,
            u,
            b,
            &mut t,
            &mut data,
            &mut dst,
        )
        .unwrap();
        assert!(r >= 0);
        match r {
            0 => Ok(false),
            1 => Ok(true),
            _ => {
                dst.truncate(r as u32 as usize);
                Err(String::from_utf8(dst).unwrap())
            }
        }
    }
}
use json::Body;
fn op(k: u32, a: bool, b: bool, n: u64, m: u64) -> u32 {
    vfy::vfy_authored(k, a, b, n, m).unwrap()
}
fn text(k: u32, x: &str, y: &str, z: &str, n: u64) -> String {
    let mut dst = vec![0; 160 + 12 * x.len() + y.len() + z.len()];
    let n = vfy::vfy_author_text(k, x.as_bytes(), y.as_bytes(), z.as_bytes(), n, &mut dst).unwrap();
    assert!(n > 0 && n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn msg(k: u32, x: &str) -> String {
    text(k, x, "", "", 0)
}
fn gate(tag: u32) -> Result<(), String> {
    if tag == 1 {
        Ok(())
    } else {
        Err(msg(tag, ""))
    }
}
fn step(s: &Step) -> (u32, bool) {
    match s {
        Step::At { .. } => (1, true),
        Step::BeforeData { .. } => (2, true),
        Step::Tap {
            form, modifiers, ..
        } => (3, matches!(form, TapForm::Press) && modifiers.is_empty()),
        Step::Type { append, .. } => (4, !append),
        Step::ExpectNoRequests { .. } => (5, true),
        Step::ExpectRequest { .. } => (6, true),
        Step::Perf { .. } => (7, true),
        _ => (8, false),
    }
}
fn asserts(steps: &[Step]) -> bool {
    steps.iter().any(|s| {
        match (
            vfy::vfy_schedule(&mut [0; 5], 0, step(s).0, false).unwrap(),
            s,
        ) {
            (1, _) => true,
            (2, Step::Perf { steps, .. }) => asserts(steps),
            (3, _) => false,
            _ => unreachable!(),
        }
    })
}
pub fn read(app: &Path) -> Result<Vec<TestDecl>, String> {
    let read = std::fs::read_to_string(app.join(msg(1, "")));
    let missing = read
        .as_ref()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
    match op(0, read.is_ok(), missing, 0, 0) {
        1 => Ok(contract::tests(&read.unwrap())
            .map_err(|e| msg(3, &e.to_string()))?
            .into_iter()
            .filter(|t| asserts(&t.steps))
            .collect()),
        2 => Ok(vec![]),
        3 => Err(msg(3, &read.unwrap_err().to_string())),
        _ => unreachable!(),
    }
}
struct Expected<'a> {
    method: &'a str,
    url: &'a str,
    body: Option<&'a str>,
    value: Option<Body>,
}
impl Expected<'_> {
    fn matches(&self, issued: &[Request]) -> Result<bool, String> {
        json::matches_request(self.method, self.url, self.value.as_ref(), issued)
    }
}
struct Schedule<'a> {
    url: String,
    inputs: Vec<Input>,
    request: Option<Expected<'a>>,
}
impl<'a> Schedule<'a> {
    fn from(test: &'a TestDecl) -> Result<Self, String> {
        let mut state = [0; 5];
        let last = test.steps.last();
        let mut url = None;
        let mut inputs = vec![];
        let request = match (
            vfy::vfy_schedule(&mut state, 1, last.map(step).unwrap_or_default().0, false).unwrap(),
            last,
        ) {
            (4, _) => return Err(msg(4, "")),
            (5, _) => return Err(msg(5, "")),
            (6, _) => None,
            (
                7,
                Some(Step::ExpectRequest {
                    method, url, body, ..
                }),
            ) => Some(Expected {
                method,
                url,
                body: body.as_deref(),
                value: json::parse_expected(body.as_deref())?,
            }),
            _ => unreachable!(),
        };
        for s in &test.steps[..test.steps.len() - 1] {
            let (t, b) = step(s);
            match (vfy::vfy_schedule(&mut state, 2, t, b).unwrap(), s) {
                (8, Step::At { location, .. }) => url = Some(location.as_str()),
                (9, _) => (),
                (10, Step::Tap { target, .. }) => inputs.push(Input::Press {
                    target: target.clone(),
                }),
                (11, Step::Type { target, text, .. }) => inputs.push(Input::Type {
                    target: target.clone(),
                    text: text.clone(),
                }),
                (12, _) => return Err(msg(20, s.kind())),
                _ => unreachable!(),
            }
        }
        let url = match vfy::vfy_schedule(&mut state, 3, 0, false).unwrap() {
            13 => return Err(msg(13, "")),
            14 => msg(14, ""),
            15 => url.unwrap().to_owned(),
            _ => unreachable!(),
        };
        Ok(Self {
            url,
            inputs,
            request,
        })
    }
}
struct Observation {
    inputs: Vec<String>,
    issued: Vec<Request>,
    checkpoint: String,
}
fn drive(client: &Client, s: &Schedule) -> Result<Observation, String> {
    let call = |op| client.call(op).map_err(|r| r.message);
    let reply = call(Op::Open(s.url.clone()))?;
    if op(6, matches!(reply, Answer::Opened(Ok(_))), false, 0, 0) == 10 {
        return Err(text(10, &s.url, &format!("{reply:?}"), "", 0));
    }
    let find = |id: &str| {
        let reply = call(Op::Sync(Question::Find { test_id: id.into() }))?;
        let node = match reply {
            Answer::Answered(Answered::Node(n)) => n,
            _ => None,
        };
        match op(8, node.is_some(), false, 0, 0) {
            1 => Ok(node.unwrap()),
            12 => Err(msg(12, id)),
            _ => unreachable!(),
        }
    };
    let work = |reply| match (op(7, matches!(reply, Answer::Work(_)), false, 0, 0), reply) {
        (1, Answer::Work(w)) => Ok(w),
        (11, _) => Err(msg(11, "")),
        _ => unreachable!(),
    };
    for input in &s.inputs {
        work(call(Op::TakeWork)?)?;
        let tag = op(
            9,
            matches!(input, Input::Press { .. }),
            matches!(input, Input::Type { .. }),
            0,
            0,
        );
        let event = match (tag, input) {
            (13, Input::Press { target }) => Event::Press {
                node: find(target)?,
            },
            (14, Input::Type { target, text }) => Event::Text {
                node: find(target)?,
                text: text.clone(),
            },
            (15, _) => return Err(msg(15, &input.to_string())),
            _ => unreachable!(),
        };
        let answer = call(Op::Input(event))?;
        if op(
            10,
            matches!(answer, Answer::Verdict(Verdict::Accepted)),
            false,
            0,
            0,
        ) == 16
        {
            return Err(text(16, &input.to_string(), &format!("{answer:?}"), "", 0));
        }
    }
    let issued = work(call(Op::TakeWork)?)?
        .into_iter()
        .map(|w| (w.method, w.url, w.body))
        .collect();
    let turns = match call(Op::Record(Range::Since(None)))? {
        Answer::Record(t) => Some(t),
        _ => None,
    };
    gate(op(
        11,
        turns.is_some(),
        false,
        turns.as_ref().map_or(0, Vec::len) as u64,
        s.inputs.len() as u64,
    ))?;
    let turns = turns.unwrap();
    gate(op(
        12,
        matches!(&turns[0].input,Input::Open{url} if url==&s.url),
        true,
        0,
        0,
    ))?;
    for (t, i) in turns[1..].iter().zip(&s.inputs) {
        gate(op(
            12,
            &t.input == i,
            matches!(t.handler, Handler::Action { .. }),
            0,
            0,
        ))?
    }
    Ok(Observation {
        inputs: turns.iter().map(|t| t.input.to_string()).collect(),
        issued,
        checkpoint: client.checkpoint(),
    })
}
fn run(app: &Path, expected: &[u8], built: Built, s: &Schedule) -> Result<Observation, String> {
    let dir = Dir(fresh()?);
    let path = app.join(msg(2, ""));
    let bytes = expected.to_owned();
    let make = move || match (op(3, matches!(built, Built::Host(_)), false, 0, 0), built) {
        (6, Built::Host(build)) => build(&bytes, crate::SESSION),
        (7, _) => {
            let compiled = Compiled::for_verification(&path)?;
            gate(op(4, compiled.plan().encode() == bytes, false, 0, 0))?;
            CoreEngine::compiled(&compiled, crate::SESSION)
        }
        _ => unreachable!(),
    };
    let started = exact_session::start_for(Some(app), &dir.0, make, Hosts::default())?;
    gate(op(5, matches!(started, Started::New(_)), false, 0, 0))?;
    let Started::New(handle) = started else {
        unreachable!()
    };
    let seen = Client::connect(&dir.0)
        .map_err(|e| e.to_string())
        .and_then(|c| drive(&c, s));
    exact_session::close(&dir.0).map_err(|r| r.message)?;
    handle.join();
    seen
}
fn issued(method: &str, url: &str, body: &[u8]) -> String {
    let mut dst = vec![0; method.len() + url.len() + 2 + body.len() * 3];
    let n = vfy::vfy_issued(method.as_bytes(), url.as_bytes(), body, &mut dst).unwrap();
    assert!(n <= dst.len() as u64);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn check(
    test: &TestDecl,
    app: &Path,
    compiled: &Compiled,
    options: &Options,
    calls: bool,
    journal: &Journal,
) -> Claim<String> {
    let checked = || -> Result<(Outcome, String), String> {
        if op(1, !test.hosts.is_empty(), calls, 0, 0) == 4 {
            return Err(msg(6, ""));
        }
        let schedule = Schedule::from(test)?;
        let depth = schedule.inputs.len() as u32;
        let states = u64::from(depth) + 1;
        if op(
            2,
            depth > options.depth,
            false,
            depth.into(),
            options.budget,
        ) == 5
        {
            return Err(text(7, "", "", "", depth.into()));
        }
        let start = Instant::now();
        let bytes = compiled.plan().encode();
        let first = run(app, &bytes, options.built, &schedule)?;
        let evidence = Evidence::Tested(Walked {
            roots: vec![schedule.url.clone()],
            depth,
            budget: states,
            states,
            deepest: depth,
            events: depth.into(),
            cut: 0,
            merge: Merge::Path,
            exact_degraded: vec![],
            varied: vec![],
            fixed: first.inputs.clone(),
            elapsed_ms: start.elapsed().as_millis() as u64,
        });
        let actual = first
            .issued
            .iter()
            .map(|(m, u, b)| issued(m, u, b))
            .reduce(|a, b| text(26, &a, &b, "", 0))
            .unwrap_or_else(|| msg(27, ""));
        let mut action = op(
            13,
            schedule.request.is_some(),
            false,
            first.issued.len() as u64,
            0,
        );
        if action == 20 {
            action = op(
                14,
                schedule.request.as_ref().unwrap().matches(&first.issued)?,
                false,
                0,
                0,
            )
        }
        if action == 21 {
            return Ok((Outcome::Held { evidence }, msg(21, &actual)));
        }
        assert_eq!(action, 22);
        let request = schedule.request.as_ref();
        let form = op(
            18,
            request.is_none(),
            request.is_some_and(|r| r.body.is_none()),
            0,
            0,
        );
        let wanted = match form {
            30 => msg(27, ""),
            31 | 32 => {
                let r = request.unwrap();
                text(form - 3, r.method, r.url, r.body.unwrap_or_default(), 0)
            }
            _ => unreachable!(),
        };
        let again = run(app, &bytes, options.built, &schedule)?;
        let counterexample = Replayed::observed(
            (&first.inputs, &first.issued),
            (again.inputs, again.issued),
            again.checkpoint,
        )?;
        Ok((
            Outcome::False {
                evidence,
                counterexample,
            },
            text(22, &wanted, &actual, "", 0),
        ))
    };
    let fork = text(24, "", "", "", test.span.line as u64);
    let old = journal.panicked(&fork);
    let result = match op(15, old.is_some(), false, 0, 0) {
        23 => Err(msg(23, &old.unwrap())),
        24 => {
            journal.fork(&fork);
            let r = checked();
            journal.done();
            r
        }
        _ => unreachable!(),
    };
    let (outcome, detail) = match (op(16, result.is_err(), false, 0, 0), result) {
        (25, Err(obligation)) => (Outcome::Unknown { obligation }, msg(25, "")),
        (26, Ok(v)) => v,
        _ => unreachable!(),
    };
    Claim::authored(test.name.clone(), outcome, detail)
}
#[cfg(test)]
#[path = "authored_tests.rs"]
mod tests;
