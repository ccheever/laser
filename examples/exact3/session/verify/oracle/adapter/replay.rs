use crate::child::Journal;
use crate::key::{self, Work};
use crate::walk::Input;
use crate::Seed;
use exact_engine_api::{Engine, Viewport};
use exact_session::api::{Answer, Code, Op, Range, Refused};
use exact_session::client::Client;
use exact_session::test_driver::{self, CompileMode};
use exact_session::{Carrying, Hosts, Started};
use std::path::{Path, PathBuf};

/// What the session reached: its state key, its checkpoint and its record's inputs.
#[derive(Clone)]
pub struct Reached {
    pub key: u64,
    pub checkpoint: String,
    pub inputs: Vec<String>,
}

/// The session's directory, removed with what it holds when dropped.
pub(crate) struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Replay `path`; when `panics`, its last input must end the session. Where a journal
/// names that replay as one whose last input ended an earlier process, it is what it reached.
pub fn replay(
    app: &Path,
    carrying: Carrying,
    (path, panics): (&[Input], bool),
    (router, journal): (&str, &Journal),
    seed: Option<Seed>,
    read: impl FnOnce(&Client) -> Result<(), String>,
) -> Result<Reached, String> {
    replay_observed(
        app,
        carrying,
        (path, panics),
        (router, journal),
        (seed, CompileMode::Verification),
        read,
    )
}

pub(crate) fn replay_observed(
    app: &Path,
    carrying: Carrying,
    (path, panics): (&[Input], bool),
    (router, journal): (&str, &Journal),
    mode: (Option<Seed>, CompileMode),
    read: impl FnOnce(&Client) -> Result<(), String>,
) -> Result<Reached, String> {
    let named = crate::facts::joined(path);
    let mut read = Some(read);
    let old = journal.ended(&named);
    match vfy::vfy_replay(0, old.is_some(), panics, path.len() as u64).unwrap() {
        1 => return Ok(old.unwrap().clone()),
        2 => panic!("{}", error(2, "", "")),
        3 | 4 => (),
        _ => unreachable!(),
    }
    with_session(app, carrying, mode, |client| {
        let mut job = [0; 2];
        let mut op = 0;
        let mut inputs = Vec::new();
        let mut checkpoint = String::new();
        let mut observed = None;
        loop {
            op = vfy::vfy_drive(op, path.len() as u64, panics, &mut job).unwrap();
            match op {
                1 => send(client, &path[job[0] as usize]).map_err(|r| r.message)?,
                2 => settle(client)?,
                3 => checkpoint = client.checkpoint(),
                4 => {
                    let result = client
                        .call(Op::Record(Range::Since(None)))
                        .map_err(|r| r.message)?;
                    let request =
                        vfy::vfy_replay(9, matches!(&result, Answer::Record(_)), false, 0).unwrap();
                    match (request, result) {
                        (25, Answer::Record(turns)) => {
                            for turn in turns {
                                let line = turn.input.to_string();
                                if vfy::vfy_record_input(line.as_bytes()).unwrap() {
                                    inputs.push(line);
                                }
                            }
                        }
                        (24, _) => return Err(error(24, "", "")),
                        _ => unreachable!(),
                    }
                }
                5 => observed = Some(observe(client, router)?.key),
                6 => {
                    let mut all = inputs.clone();
                    all.push(path[job[0] as usize].to_string());
                    journal.reached(
                        &named,
                        &Reached {
                            key: observed.unwrap(),
                            checkpoint: checkpoint.clone(),
                            inputs: all,
                        },
                    );
                }
                7 => {
                    let input = &path[job[0] as usize];
                    let reply = send(client, input);
                    let closed = matches!(&reply,Err(r) if r.code==Code::Closed);
                    match vfy::vfy_replay(11, closed, false, 0).unwrap() {
                        28 => inputs.push(input.to_string()),
                        29 => return Err(error(29, &input.to_string(), &format!("{reply:?}"))),
                        _ => unreachable!(),
                    }
                }
                8 => read.take().unwrap()(client)?,
                9 => {
                    return Ok((
                        Reached {
                            key: observed.unwrap(),
                            checkpoint,
                            inputs,
                        },
                        panics,
                    ))
                }
                _ => unreachable!(),
            }
        }
    })
}

pub(crate) fn with_session<T>(
    app: &Path,
    carrying: Carrying,
    (seed, mode): (Option<Seed>, CompileMode),
    run: impl FnOnce(&mut Client) -> Result<(T, bool), String>,
) -> Result<T, String> {
    let dir = Dir(fresh()?);
    let started = match vfy::vfy_replay(1, true, seed == Some(Seed::RestoresPanic), 0).unwrap() {
        5 => {
            let made = app.to_path_buf();
            exact_session::start_for(
                Some(app),
                &dir.0,
                move || mode.engine(&made).map(crate::seed::Panics),
                Hosts::default(),
            )?
        }
        6 => test_driver::start_replay(&dir.0, app, carrying, mode)?,
        _ => unreachable!(),
    };
    let op = vfy::vfy_replay(2, matches!(&started, Started::New(_)), false, 0).unwrap();
    let handle = match (op, started) {
        (8, Started::New(h)) => h,
        (7, _) => return Err(error(7, "", "")),
        _ => unreachable!(),
    };
    let answer = Client::connect(&dir.0)
        .map_err(|e| e.to_string())
        .and_then(|mut c| run(&mut c));
    let ended = answer.as_ref().is_ok_and(|(_, v)| *v);
    let op = vfy::vfy_replay(3, answer.is_ok(), ended, 0).unwrap();
    let value = answer.map(|(v, _)| v);
    if op == 9 {
        return value;
    }
    assert_eq!(op, 10);
    let closed = exact_session::close(&dir.0).map_err(|e| e.message);
    if vfy::vfy_replay(4, closed.is_ok(), false, 0).unwrap() == 11 {
        handle.join();
    }
    exact_session::after_close(value, closed).map(|(v, _)| v)
}
fn error(op: u32, a: &str, b: &str) -> String {
    let mut bytes = vec![0; 128 + a.len() + b.len()];
    let n = vfy::vfy_replay_error(op, a.as_bytes(), b.as_bytes(), &mut bytes).unwrap();
    assert!(n > 0 && n <= bytes.len() as u64);
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}
pub(crate) fn fresh() -> Result<PathBuf, String> {
    let clock = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let journal = std::env::var_os(crate::child::JOURNAL).map(PathBuf::from);
    let base = journal.as_ref().and_then(|p| p.parent());
    let dir = match vfy::vfy_replay(12, base.is_some(), false, 0).unwrap() {
        30 => base.unwrap().to_owned(),
        31 => std::env::temp_dir(),
        _ => unreachable!(),
    };
    for i in 0.. {
        let mut buf = [0; 96];
        let n = vfy::vfy_directory(
            std::process::id(),
            clock.as_secs(),
            clock.subsec_nanos(),
            i,
            &mut buf,
        )
        .unwrap();
        assert!(n > 0 && n <= 96);
        let path = dir.join(std::str::from_utf8(&buf[..n as usize]).unwrap());
        let made = std::fs::create_dir(&path);
        let occupied = made
            .as_ref()
            .is_err_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists);
        match vfy::vfy_replay(5, made.is_ok(), occupied, i.into()).unwrap() {
            13 => return Ok(path),
            14 => return Err(error(14, &made.unwrap_err().to_string(), "")),
            15 => return Err(error(15, "", "")),
            16 => continue,
            _ => unreachable!(),
        }
    }
    unreachable!()
}
pub(crate) fn observe(client: &mut Client, router: &str) -> Result<key::Observed, String> {
    let url = client.url();
    let writes = client
        .turns(0)
        .into_iter()
        .flat_map(|t| t.writes)
        .map(|w| (w.slot, w.value));
    let work: Work = client
        .outstanding()
        .into_iter()
        .map(|w| (w.capability.ticket, (w.method, w.url, w.target, w.body)))
        .collect();
    let mut revision = client.take_revision();
    if vfy::vfy_replay(7, revision.is_ok(), matches!(revision, Ok(Some(_))), 0).unwrap() == 20 {
        let v = |i| vfy::vfy_viewport(i).unwrap();
        client.resize(Viewport {
            width: v(0),
            height: v(1),
            font: v(2),
        });
        revision = client.take_revision();
    }
    let shown = revision.and_then(|rev| {
        let mut snap = exact_scene::Snapshot::default();
        if vfy::vfy_replay(8, rev.is_some(), false, 0).unwrap() == 22 {
            return Err(error(22, "", ""));
        }
        snap.apply(&rev.unwrap())?;
        Ok(key::Snapshot::Core(snap))
    });
    key::observe(url, shown, writes, work, router, vec![])
}
fn render(input: &str, quote: bool) -> Result<String, String> {
    let mut buf = vec![0; 64 + input.len() * 6];
    let n = vfy::vfy_step(input.as_bytes(), quote, &mut buf).unwrap();
    assert!(n != 0 && n != -1 && n != -2 && n.unsigned_abs() <= buf.len() as u64);
    buf.truncate(n.unsigned_abs() as usize);
    let value = String::from_utf8(buf).unwrap();
    if n > 0 {
        Ok(value)
    } else {
        Err(value)
    }
}
pub(crate) fn test_steps(inputs: &[String]) -> Result<Vec<String>, String> {
    inputs.iter().map(|s| render(s, false)).collect()
}
pub(crate) fn quote(text: &str) -> String {
    render(text, true).unwrap()
}
pub(crate) use exact_session::test_driver::{run_step as test_step, settle};
fn send(client: &mut Client, input: &Input) -> Result<(), Refused> {
    let event = input.event();
    let op = vfy::vfy_replay(6, event.is_some(), matches!(input, Input::Open(_)), 0).unwrap();
    match (op, input) {
        (17, Input::Open(url)) => client
            .open(url)
            .map(drop)
            .map_err(|r| Refused::new(Code::Malformed, r.detail)),
        (18, _) => client.call(Op::Input(event.unwrap())).map(drop),
        (19, _) => Err(Refused::new(Code::Malformed, error(19, "", ""))),
        _ => unreachable!(),
    }
}
