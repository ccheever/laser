//! Synchronous projection of K requests onto the session and Contract APIs.
use crate::api::{Answer, Op};
use crate::client::Client;
pub use crate::origin::observed::start_observed_module_collection;
use crate::test_faults::Faults;
pub use crate::test_faults::{Failure, Hit};
use crate::{Carrying, Hosts, Started};
use contract_syntax::{LayoutOperand, Step, TapForm, TestDecl};
use exact_engine_api::{Answered, Event, Question, Verdict};
use ses_bindings as k;
use std::path::{Path, PathBuf};

fn len(n: usize) -> u32 {
    n.try_into().expect("driver slice exceeds u32")
}
fn text(mut write: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut bytes = vec![0; 128];
    loop {
        match write(&mut bytes).unwrap() {
            -1 => {
                let next = k::ses_driver_grow(len(bytes.len())).unwrap() as usize;
                assert!(next > bytes.len(), "exhausted one output loan");
                bytes.resize(next, 0);
            }
            n => {
                assert!(n >= 0 && n as usize <= bytes.len());
                bytes.truncate(n as usize);
                return String::from_utf8(bytes).unwrap();
            }
        }
    }
}
fn emit(out: &mut String, code: u32, args: &[&str]) {
    let mut literal = [0; 512];
    let mut parts = [k::SesDriverPart::default(); 16];
    let n = k::ses_driver_parts(code, &mut literal, &mut parts).unwrap();
    for part in &parts[..n as usize] {
        let field = if part.slot == 0 {
            std::str::from_utf8(&literal[part.first as usize..(part.first + part.count) as usize])
                .unwrap()
        } else {
            args[part.slot as usize - 1]
        };
        out.push_str(field);
    }
}
fn msg(code: u32, args: &[&str]) -> String {
    let mut output = String::new();
    emit(&mut output, code, args);
    output
}
fn quote(s: &str) -> String {
    let mut out = Vec::new();
    let mut rest = s;
    loop {
        let take = rest.floor_char_boundary(1 << 20);
        let mut buf = vec![0; 12 * take + 2];
        let n = k::ses_driver_quote(rest[..take].as_bytes(), &mut buf).unwrap() as usize;
        let last = take == rest.len();
        out.extend_from_slice(&buf[usize::from(!out.is_empty())..n - usize::from(!last)]);
        if last {
            return String::from_utf8(out).unwrap();
        }
        rest = &rest[take..];
    }
}
fn number(v: f64) -> String {
    text(|dst| k::ses_driver_number(v, dst))
}
fn pack<'a>(words: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = vec![];
    let ends = words
        .map(|s| {
            bytes.extend_from_slice(s.as_bytes());
            len(bytes.len())
        })
        .collect();
    (bytes, ends)
}
fn join<'a>(words: impl Iterator<Item = &'a str>, sep: &str, quote: &str, suffix: &str) -> String {
    let mut out = String::new();
    for (i, word) in words.enumerate() {
        emit(&mut out, if i == 0 { 41 } else { 42 }, &[sep, quote, word]);
    }
    emit(&mut out, 43, &[suffix]);
    out
}
fn tag(step: &Step) -> u32 {
    len(Step::KINDS
        .iter()
        .position(|&kind| kind == step.kind())
        .unwrap())
}

#[derive(Clone, Copy)]
pub enum CompileMode {
    Development,
    Authored,
    Verification,
}
impl CompileMode {
    pub(crate) fn compiled(self, app: &Path) -> Result<exact_core_engine::Compiled, String> {
        self.compiled_with_refusal(app, |error| error.to_string())
    }
    pub(crate) fn compiled_with_refusal(
        self,
        app: &Path,
        refuse: impl FnOnce(contract::CompileError) -> String,
    ) -> Result<exact_core_engine::Compiled, String> {
        use exact_core_engine::Compiled;
        let entry = entry(app);
        match k::ses_driver_mode(self as u32).unwrap() {
            0 | 1 => Compiled::with_refusal(&entry, refuse),
            2 => Compiled::verification_with_refusal(&entry, refuse),
            _ => unreachable!(),
        }
    }
    pub fn engine(self, app: &Path) -> Result<exact_core_engine::CoreEngine, String> {
        self.start(&self.compiled(app)?, crate::identity(app))
    }
    pub(crate) fn start(
        self,
        app: &exact_core_engine::Compiled,
        session: u64,
    ) -> Result<exact_core_engine::CoreEngine, String> {
        use exact_core_engine::CoreEngine;
        match k::ses_driver_mode(self as u32).unwrap() {
            1 => CoreEngine::compiled_for_test(app, session, false),
            0 | 2 => CoreEngine::compiled(app, session),
            _ => unreachable!(),
        }
    }
}
pub(crate) fn entry(app: &Path) -> PathBuf {
    let mut leaf = [0; 32];
    let n = k::ses_driver_entry(app.is_file(), &mut leaf).unwrap();
    if n == 0 {
        app.to_owned()
    } else {
        app.join(std::str::from_utf8(&leaf[..n as usize]).unwrap())
    }
}
pub(crate) fn standalone(root: &str, engine: &exact_core_engine::CoreEngine) -> Result<(), String> {
    let asked = engine.own_app_sources();
    match k::ses_driver_standalone(len(asked.len())).unwrap() {
        0 => Ok(()),
        code => Err(msg(
            code,
            &[root, &join(asked.iter().map(|s| s.as_str()), ", ", "`", "")],
        )),
    }
}
fn start(
    dir: &Path,
    app: &Path,
    carrying: Carrying,
    mode: CompileMode,
    suite: Option<&crate::startup::SuitePlan>,
    faults: Option<Faults>,
) -> Result<Started, String> {
    let options = k::ses_driver_start(mode as u32, faults.is_none(), suite.is_some()).unwrap();
    let m = [
        CompileMode::Development,
        CompileMode::Authored,
        CompileMode::Verification,
    ][(options & 3) as usize];
    let cfg = (
        Hosts::default(),
        suite.filter(|_| options & 8 != 0),
        faults.filter(|_| options & 4 != 0),
        None,
        m,
    );
    crate::start_chosen(dir, app, cfg, carrying, crate::app_calls)
}
pub fn start_replay(
    dir: &Path,
    app: &Path,
    carrying: Carrying,
    mode: CompileMode,
) -> Result<Started, String> {
    start(dir, app, carrying, mode, None, None)
}
pub fn parse(app: &Path, source: &str, mode: CompileMode) -> Result<Vec<TestDecl>, String> {
    let tests = contract::tests(source).map_err(|e| e.to_string())?;
    let steps = tests.iter().flat_map(|t| &t.steps);
    let tags = steps.clone().map(tag).collect::<Vec<_>>();
    if k::ses_test_parse(&tags, mode as u32).unwrap() == 1 {
        let declared = mode.engine(app)?.own_app_sources();
        let (data, ends) = pack(declared.iter().map(|s| s.as_str()));
        let mut start = 0;
        let mut steps = steps;
        loop {
            let index = k::ses_driver_source(&tags, start).unwrap();
            if index == 0 {
                break;
            }
            let step = steps.nth((index - start - 1) as usize).unwrap();
            start = index;
            if let Step::FailCall { source, span, .. } = step {
                if !k::ses_driver_declared(source.as_bytes(), &data, &ends).unwrap() {
                    let names = if declared.is_empty() {
                        msg(37, &[])
                    } else {
                        join(declared.iter().map(|s| s.as_str()), ", ", "", "")
                    };
                    return Err(msg(2, &[&span.to_string(), &quote(source), &names]));
                }
            }
        }
    }
    Ok(tests)
}

#[derive(Debug, Default)]
pub struct TestResult {
    pub assertions: Vec<String>,
    pub failures: Vec<String>,
    pub hits: Vec<Hit>,
    pub carrier_asks: usize,
}
pub fn run<T>(
    app: &Path,
    carrying: Carrying,
    test: &TestDecl,
    mode: CompileMode,
    read: impl FnOnce(&mut Client, TestResult) -> Result<T, String>,
) -> Result<(T, Vec<String>), String> {
    run_case(app, carrying, test, mode, None, read)
}
pub(crate) fn run_case<T>(
    app: &Path,
    carrying: Carrying,
    test: &TestDecl,
    mode: CompileMode,
    suite: Option<&crate::startup::SuitePlan>,
    read: impl FnOnce(&mut Client, TestResult) -> Result<T, String>,
) -> Result<(T, Vec<String>), String> {
    let mut read = Some(read);
    let mut carrying = Some(carrying);
    let mut dir = None::<Dir>;
    let mut client = None;
    let mut handle = None;
    let mut result = None;
    let mut closing = None;
    let mut error = None;
    let faults = Faults::default();
    let mut req = k::ses_test_run(crate::identity(app), 1, !test.hosts.is_empty()).unwrap();
    while req.op != 0 {
        let mut done = k::SesCompletion {
            session: req.session,
            epoch: req.epoch,
            serial: req.serial,
            status: 0,
            resource: req.resource,
            payload: 0,
            count: 0,
        };
        match req.op {
            1 => match Dir::fresh() {
                Ok(d) => {
                    dir = Some(d);
                    done.resource = 1;
                }
                Err(e) => {
                    error = Some(e);
                    done.status = 1;
                }
            },
            2 => match start(
                &dir.as_ref().unwrap().0,
                app,
                carrying.take().unwrap(),
                mode,
                suite,
                Some(faults.clone()),
            ) {
                Ok(Started::New(h)) => handle = Some(h),
                Ok(_) => done.status = 2,
                Err(e) => {
                    error = Some(e);
                    done.status = 1;
                }
            },
            3 => match Client::connect(&dir.as_ref().unwrap().0) {
                Ok(c) => client = Some(c),
                Err(e) => {
                    result = Some(Err(e.to_string()));
                    done.status = 1;
                }
            },
            4 => {
                let mut c = client.take().unwrap();
                let r = drive(&mut c, test, &faults, app);
                let value = read.take().unwrap()(&mut c, r);
                done.status = u32::from(value.is_err());
                result = Some(value);
            }
            5 => {
                let closed = crate::close(&dir.as_ref().unwrap().0).map_err(|e| e.message);
                done.status = u32::from(closed.is_err());
                closing = Some(closed);
            }
            6 => handle.take().unwrap().join(),
            7 => drop(dir.take()),
            _ => unreachable!(),
        }
        let next = k::ses_driver_resume(&req, &done).unwrap();
        assert_ne!(next.serial, req.serial);
        req = next;
    }
    match req.payload {
        1 => Err(msg(3, &[&quote(&test.name)])),
        2 | 3 => Err(error.unwrap()),
        4 => Err(msg(4, &[])),
        _ => crate::after_close(result.unwrap(), closing.unwrap()),
    }
}

pub(crate) struct Dir(PathBuf);
impl Dir {
    pub(crate) fn fresh() -> Result<Self, String> {
        use std::hash::{BuildHasher, RandomState};
        let random = RandomState::new();
        let mut buf = [0; 27];
        for attempt in 0u32.. {
            let n = k::ses_driver_dir(attempt, random.hash_one(attempt), &mut buf).unwrap();
            if n == 0 {
                return Err(msg(5, &[]));
            }
            let path = std::env::temp_dir().join(std::str::from_utf8(&buf[..n as usize]).unwrap());
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        unreachable!()
    }
    #[cfg(test)]
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn call(client: &Client, op: Op) -> Result<Answer, String> {
    client.call(op).map_err(|r| r.message)
}
fn find(client: &Client, target: &str) -> Result<Option<u32>, String> {
    match call(
        client,
        Op::Sync(Question::Find {
            test_id: target.into(),
        }),
    )? {
        Answer::Answered(Answered::Node(node)) => Ok(node),
        _ => Err(msg(k::ses_driver_answer(3, 0).unwrap(), &[&quote(target)])),
    }
}
fn open(client: &Client, location: &str) -> Result<(), String> {
    let answer = call(client, Op::Open(location.into()))?;
    let code = k::ses_driver_answer(
        1,
        match &answer {
            Answer::Opened(Ok(_)) => 1,
            Answer::Opened(Err(_)) => 2,
            _ => 0,
        },
    )
    .unwrap();
    match (code, answer) {
        (9, _) => settle(client),
        (19, Answer::Opened(Err(why))) => Err(msg(code, &[location, &why.refusal().detail])),
        _ => Err(msg(code, &[location])),
    }
}
fn resize(client: &Client, w: f64, h: f64) -> Result<(), String> {
    let view = exact_engine_api::Viewport {
        width: w as f32,
        height: h as f32,
        ..exact_engine_api::DEFAULT_VIEWPORT
    };
    let accepted = matches!(
        call(client, Op::Resize(view))?,
        Answer::Verdict(Verdict::Accepted)
    );
    match k::ses_driver_answer(2, u32::from(accepted)).unwrap() {
        0 => Ok(()),
        code => Err(msg(code, &[&number(w), &number(h)])),
    }
}
pub fn settle(client: &Client) -> Result<(), String> {
    loop {
        let Answer::Calls(calls) = call(client, Op::Calls)? else {
            return Err(msg(k::ses_driver_answer(4, 0).unwrap(), &[]));
        };
        let (states, ends) = pack(calls.iter().map(|c| c.settled.as_str()));
        let wait = k::ses_settle(&states, &ends).unwrap();
        if wait == 0 {
            return Ok(());
        }
        call(
            client,
            Op::Wait {
                until: crate::api::Until::Settled(calls[wait as u32 as usize - 1].ticket),
                within_ms: (wait >> 32) as _,
                host: None,
            },
        )?;
    }
}
pub fn run_step(client: &Client, step: &Step) -> Result<(), String> {
    let mut parts = Vec::<String>::new();
    let (mut press, mut modifiers, mut append) = (false, false, false);
    let (mut target, mut arg, mut input) = ("", "", "");
    match step {
        Step::Tap {
            target: t,
            form,
            modifiers: m,
            ..
        } => {
            target = t;
            press = matches!(form, TapForm::Press);
            modifiers = !m.is_empty();
        }
        Step::Type {
            target: t,
            text,
            append: a,
            ..
        } => {
            target = t;
            input = text;
            append = *a;
        }
        Step::Clock { arg: a, .. } => arg = a,
        _ => {}
    }
    let mut state =
        k::ses_driver_event(tag(step), press, modifiers, append, arg.as_bytes()).unwrap();
    loop {
        let event = match state.op {
            0 => return Ok(()),
            1 => {
                let Step::At { location, .. } = step else {
                    unreachable!()
                };
                return open(client, location);
            }
            2 => {
                let Step::Resize { width, height, .. } = step else {
                    unreachable!()
                };
                return resize(client, *width, *height);
            }
            3 => {
                let node = find(client, target)?;
                assert!(k::ses_driver_replied(
                    &mut state,
                    node.is_some(),
                    node.unwrap_or_default()
                )
                .unwrap());
                continue;
            }
            4 => {
                let reply = call(client, Op::Sync(Question::Text { node: state.node }))?;
                let success = if let Answer::Answered(Answered::Texts(t)) = reply {
                    parts = t;
                    true
                } else {
                    false
                };
                assert!(k::ses_driver_replied(&mut state, success, 0).unwrap());
                continue;
            }
            5 => Event::Press { node: state.node },
            6 => Event::Text {
                node: state.node,
                text: join(parts.iter().map(String::as_str), "", "", input),
            },
            7 => Event::Back,
            8 => Event::Clock {
                by_ms: Some(f64::from_bits(state.clock)),
            },
            9 => return settle(client),
            10 | 14 => return Err(msg(state.op, &[step.kind()])),
            11..=13 => return Err(msg(state.op, &[&quote(target)])),
            15 => return Err(msg(state.op, &[])),
            _ => unreachable!(),
        };
        let success = matches!(
            call(client, Op::Input(event))?,
            Answer::Verdict(Verdict::Accepted)
        );
        assert!(k::ses_driver_replied(&mut state, success, 0).unwrap());
    }
}

#[derive(Default)]
struct IdLoans {
    state: k::SesDriverNames,
    bytes: Vec<u8>,
    ends: Vec<u32>,
}
impl IdLoans {
    fn visit(&mut self, app: &Path) {
        let Ok(sources) = crate::authored::Sources::read(app) else {
            return;
        };
        for (_, _, source) in sources.contracts() {
            if let Some(parsed) = source.and_then(|s| contract_syntax::parse(s).ok()) {
                for (_, attr) in crate::authored::test_ids(&parsed) {
                    if let contract_syntax::Expr::Str(s, _) = &attr.value {
                        self.bytes.resize(self.bytes.len() + s.len(), 0);
                        self.ends.push(0);
                        assert!(k::ses_driver_add(
                            &mut self.state,
                            s.as_bytes(),
                            &mut self.bytes,
                            &mut self.ends
                        )
                        .unwrap());
                    }
                }
            }
        }
    }
    fn hint(&mut self, app: &Path, target: &str) -> String {
        if k::ses_driver_load(&mut self.state).unwrap() {
            self.visit(app);
        }
        let mut id = vec![0; self.bytes.len()];
        let n = k::ses_driver_suggest(
            self.state,
            target.as_bytes(),
            &self.bytes,
            &self.ends,
            &mut id,
        )
        .unwrap();
        if n == -3 {
            return String::new();
        }
        msg(
            30,
            &[&quote(std::str::from_utf8(&id[..n as usize]).unwrap())],
        )
    }
}
type Issued = (String, String, Vec<u8>);
fn take(
    client: &Client,
    faults: &Faults,
    cursor: &mut k::SesDriverCursor,
) -> Result<Vec<Issued>, String> {
    let Answer::Work(work) = call(client, Op::TakeWork)? else {
        return Err(msg(k::ses_driver_answer(5, 0).unwrap(), &[]));
    };
    let mut issued = work
        .into_iter()
        .map(|w| (w.method, w.url, w.body))
        .collect::<Vec<_>>();
    let table = faults.lock();
    use exact_engine_api::Reply;
    let first = cursor.observed as usize;
    for page in table.hits[first..].chunks(256) {
        let replies = page
            .iter()
            .map(|h| match h.reply {
                Reply::Response { .. } => 0,
                Reply::Failed { .. } => 1,
                Reply::Called(_) => 2,
                Reply::Durable(_) => 3,
                #[allow(unreachable_patterns)]
                _ => 4,
            })
            .collect::<Vec<_>>();
        let mut selected = [0; 256];
        let offset = cursor.observed;
        let n = k::ses_driver_take(cursor, offset, &replies, &mut selected).unwrap();
        for &i in &selected[..n as usize] {
            let w = &page[i as usize].work;
            issued.push((w.method.clone(), w.url.clone(), w.body.clone()));
        }
    }
    Ok(issued)
}
fn request_line((m, u, b): &Issued) -> String {
    if m.len() + u.len() + b.len() < 4096 {
        return text(|dst| k::ses_driver_http(m.as_bytes(), u.as_bytes(), b, dst));
    }
    let mut stream = k::SesDriverStream::default();
    let mut dst = vec![0; 3 * 65536 + 1];
    let mut bytes = Vec::new();
    for (i, mut part) in [m.as_bytes(), u.as_bytes(), b.as_slice()]
        .into_iter()
        .enumerate()
    {
        let mut space = i != 0;
        loop {
            let n = part.len().min(65536);
            assert!(
                k::ses_driver_chunk(&mut stream, &part[..n], n == part.len(), space, &mut dst)
                    .unwrap()
            );
            bytes.extend_from_slice(&dst[..stream.written as usize]);
            part = &part[stream.read as usize..];
            if part.is_empty() {
                break;
            }
            space = false;
        }
    }
    bytes.truncate(stream.end as usize);
    String::from_utf8(bytes).unwrap()
}
fn released(issued: &[Issued]) -> String {
    if issued.is_empty() {
        return msg(32, &[]);
    }
    let parts = issued.iter().map(request_line).collect::<Vec<_>>();
    join(parts.iter().map(String::as_str), ", ", "", "")
}
fn layout(client: &Client, step: &Step) -> Result<Option<String>, String> {
    let Step::ExpectLayout {
        target,
        dimension,
        comparison,
        value,
        tolerance,
        ..
    } = step
    else {
        unreachable!()
    };
    let mut measures = vec![(target.clone(), dimension.clone())];
    let (pair, expected) = match value {
        LayoutOperand::Points(p) => (false, *p),
        LayoutOperand::BoxMeasure {
            target,
            dimension,
            offset,
            ..
        } => {
            measures.push((target.clone(), dimension.clone()));
            (true, offset.unwrap_or(0.))
        }
    };
    let Answer::Layout(read) = call(client, Op::Layout(measures))? else {
        return Err(msg(k::ses_driver_answer(6, 0).unwrap(), &[]));
    };
    let obs = match read {
        Ok(v) => v,
        Err(reason) => return Ok(Some(reason)),
    };
    let first = obs.first().copied().unwrap_or_default();
    let other = obs.get(1).copied().unwrap_or_default();
    let within = tolerance.unwrap_or(0.);
    match k::ses_driver_layout(
        pair,
        len(obs.len()),
        *comparison as u32,
        first,
        other,
        expected,
        within,
    )
    .unwrap()
    {
        0 => Ok(None),
        1 => {
            let left = match value {
                LayoutOperand::Points(_) => msg(24, &[&quote(target), dimension]),
                LayoutOperand::BoxMeasure {
                    target: t,
                    dimension: d,
                    ..
                } => msg(25, &[&quote(t), d, &quote(target), dimension]),
            };
            let sign = msg(38 + *comparison as u32, &[]);
            Ok(Some(msg(
                26,
                &[
                    &left,
                    &sign,
                    &number(expected),
                    &number(within),
                    &number(k::ses_driver_measured(pair, first, other).unwrap()),
                ],
            )))
        }
        n => Err(msg(20 + n, &[])),
    }
}

fn lines(
    client: &Client,
    test: &TestDecl,
    faults: &Faults,
    app: &Path,
    assertions: &mut Vec<String>,
) -> Result<(), String> {
    let tags = test.steps.iter().map(tag).collect::<Vec<_>>();
    let mut cursor = k::ses_driver_begin(&tags).unwrap();
    let mut known = IdLoans::default();
    loop {
        let cmd = k::ses_driver_next(&tags, &mut cursor).unwrap();
        if cmd == 0 {
            break;
        }
        let op = (cmd >> 32) as u32;
        let i = cmd as u32 as usize;
        if op == 12 {
            let location = match i {
                0 => "/",
                _ => match &test.steps[i - 1] {
                    Step::At { location, .. } => location,
                    _ => unreachable!(),
                },
            };
            open(client, location)?;
            continue;
        }
        let step = &test.steps[i];
        match (op, step) {
            (2, Step::Size { width, height, .. }) => resize(client, *width, *height)?,
            (3, _) => assert!(faults.lock().arm(step)),
            (4, _) => return Err(msg(7, &[step.kind()])),
            (
                5,
                Step::ExpectTree {
                    target, present, ..
                },
            ) => {
                let code = k::ses_driver_tree(*present, find(client, target)?.is_some()).unwrap();
                if code != 0 {
                    assertions.push(msg(code, &[&quote(target)]))
                }
            }
            (6, _) => assertions.extend(layout(client, step)?),
            (7, Step::ExpectText { target, value, .. }) => {
                if let Some(node) = find(client, target)? {
                    let Answer::Answered(Answered::Texts(t)) =
                        call(client, Op::Sync(Question::Text { node }))?
                    else {
                        return Err(msg(k::ses_driver_answer(7, 0).unwrap(), &[&quote(target)]));
                    };
                    let actual = join(t.iter().map(String::as_str), " ", "", "");
                    if !k::ses_driver_equal(actual.as_bytes(), value.as_bytes()).unwrap() {
                        assertions.push(msg(28, &[&quote(target), &quote(value), &quote(&actual)]))
                    }
                } else {
                    assertions.push(msg(
                        29,
                        &[&quote(target), &quote(value), &known.hint(app, target)],
                    ))
                }
            }
            (8, _) => {
                let issued = take(client, faults, &mut cursor)?;
                let code = k::ses_driver_no_requests(len(issued.len())).unwrap();
                if code != 0 {
                    assertions.push(msg(code, &[&released(&issued)]))
                }
            }
            (
                9,
                Step::ExpectRequest {
                    method, url, body, ..
                },
            ) => {
                let expected = crate::request_json::parse_expected(body.as_deref())?;
                let issued = take(client, faults, &mut cursor)?;
                if !crate::request_json::matches_request(method, url, expected.as_ref(), &issued)? {
                    let empty = Issued::default();
                    let (m, u, b) = issued.first().unwrap_or(&empty);
                    let code = k::ses_driver_request(
                        body.is_some(),
                        len(issued.len()),
                        method.as_bytes(),
                        url.as_bytes(),
                        m.as_bytes(),
                        u.as_bytes(),
                        b,
                    )
                    .unwrap();
                    let list = released(&issued);
                    assertions.push(match body {
                        Some(body) => msg(code, &[method, url, body, &list]),
                        None => msg(code, &[method, url, &list]),
                    });
                }
            }
            (11, _) => {
                take(client, faults, &mut cursor)?;
            }
            (10, _) => {
                if let Err(e) = run_step(client, step) {
                    if k::ses_driver_hintable(tags[i], e.as_bytes()).unwrap() {
                        let (Step::Tap { target, .. } | Step::Type { target, .. }) = step else {
                            unreachable!()
                        };
                        return Err(msg(31, &[&e, &known.hint(app, target)]));
                    }
                    return Err(e);
                }
            }
            _ => unreachable!(),
        }
    }
    Ok(())
}

fn drive(client: &Client, test: &TestDecl, faults: &Faults, app: &Path) -> TestResult {
    let mut assertions = Vec::new();
    let refused = lines(client, test, faults, app, &mut assertions).err();
    let mut table = faults.lock();
    let unmet = table.unmet();
    let (u, e) = (len(unmet.len()), len(table.errors.len()));
    let r = k::ses_driver_publish(
        len(assertions.len()),
        u,
        e,
        len(table.hits.len()),
        refused.is_some(),
        table.carrier_asks as u64,
    )
    .unwrap();
    let mut groups = [
        unmet.into_iter(),
        std::mem::take(&mut table.errors).into_iter(),
        Vec::from_iter(refused).into_iter(),
    ];
    let failures = (0..r.failures)
        .map(|i| {
            groups[k::ses_driver_failure(i, u, e).unwrap() as usize]
                .next()
                .unwrap()
        })
        .collect();
    assertions.truncate(r.assertions as usize);
    TestResult {
        assertions,
        failures,
        hits: table.hits.drain(..r.hits as usize).collect(),
        carrier_asks: r.carrier_asks as usize,
    }
}

#[cfg(test)]
#[path = "test_driver_tests.rs"]
mod tests;
