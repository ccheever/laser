use crate::ffi::*;
use exact_model::fixtures::Fixture;
use exact_model::*;
use exact_plan::Plan;
use std::{fmt, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CannotTake {
    pub transition: String,
    pub lacks: String,
}

impl fmt::Display for CannotTake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.transition.len().saturating_add(self.lacks.len()) > 65536 {
            return write_parts(f, &self.transition, &self.lacks, 65536);
        }
        let mut dst = vec![0; self.transition.len() + self.lacks.len() + 14];
        let n =
            ee_cannot_take(self.transition.as_bytes(), self.lacks.as_bytes(), &mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
// For a long message, repeat the K formatter on scalar-aligned chunks.
// Only the first prefix and the last separator belong in the stream.
pub(crate) fn write_parts(
    f: &mut impl fmt::Write,
    mut transition: &str,
    mut lacks: &str,
    limit: usize,
) -> fmt::Result {
    let mut buf = vec![0; limit + 14];
    let mut first = true;
    loop {
        let n = transition.floor_char_boundary(limit);
        let (part, tail) = transition.split_at(n);
        let size = ee_cannot_take(part.as_bytes(), &[], &mut buf).unwrap() as usize;
        let start = if first { 0 } else { size - 2 - n };
        let end = if tail.is_empty() { size } else { size - 2 };
        f.write_str(std::str::from_utf8(&buf[start..end]).unwrap())?;
        if tail.is_empty() {
            break;
        }
        transition = tail;
        first = false;
    }
    while !lacks.is_empty() {
        let n = lacks.floor_char_boundary(limit);
        let (part, tail) = lacks.split_at(n);
        let size = ee_cannot_take(&[], part.as_bytes(), &mut buf).unwrap() as usize;
        f.write_str(std::str::from_utf8(&buf[size - n..size]).unwrap())?;
        lacks = tail;
    }
    Ok(())
}
impl std::error::Error for CannotTake {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostPolicy {
    Discard,
    Keep,
}

impl HostPolicy {
    pub fn parse(text: &str) -> Result<Self, String> {
        // No policy literal has eight bytes. K rejects the prefix of
        // any longer string, including one larger than a single loan.
        match ee_policy(&text.as_bytes()[..text.len().min(8)]).unwrap() {
            0 => Ok(Self::Discard),
            1 => Ok(Self::Keep),
            v => Err(policy(v)),
        }
    }
    pub fn as_str(self) -> &'static str {
        static TEXT: [std::sync::OnceLock<String>; 2] = [const { std::sync::OnceLock::new() }; 2];
        TEXT[self as usize].get_or_init(|| policy(self as u32))
    }
}
fn policy(v: u32) -> String {
    let mut dst = [0; 32];
    let n = ee_policy_text(v, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

#[derive(Clone)]
pub struct Prepared {
    pub(crate) app: Fixture,
    plan: Arc<Plan>,
    config: u32,
}
impl Prepared {
    pub fn with_host(mut self, host: HostPolicy) -> Self {
        self.config = ee_config(self.app as u32, host as u32).unwrap();
        self
    }
    pub fn host(&self) -> HostPolicy {
        [HostPolicy::Discard, HostPolicy::Keep]
            [ee_config_field(self.config, true).unwrap() as usize]
    }
    pub fn subject_id(&self) -> u16 {
        ee_config_field(self.config, false).unwrap() as u16
    }
    pub fn plan(&self) -> &Plan {
        &self.plan
    }
    pub fn source(app: Fixture) -> &'static str {
        let span =
            ee_source_span(app as _, SOURCES.as_bytes(), &mut vec![0; SOURCES.len()]).unwrap();
        assert_ne!(span, 0);
        &SOURCES[(span >> 32) as usize..][..span as u32 as usize]
    }
    pub fn compile(app: Fixture) -> Result<Self, String> {
        let plan = compile_plan(app, None).map_err(|e| fixture_error(app, &e))?;
        Ok(Self {
            app,
            plan: Arc::new(plan),
            config: ee_config(app as u32, 0).unwrap(),
        })
    }
}

pub(crate) fn fixture_error(app: Fixture, e: &str) -> String {
    let mut dst = vec![0; 34 + e.len()];
    let n = ee_fixture_error(app as _, e.as_bytes(), &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn decode(text: &str) -> Result<Schedule, String> {
    let mut m = vec![0; 64 + text.len()];
    let mut dst = vec![0; 2 + text.len()];
    loop {
        let n = ee_decode_schedule(text.as_bytes(), &mut m, &mut dst).unwrap();
        let span = |offset: u64, len: u64| {
            let data = &m[offset as usize..][..len as usize];
            String::from_utf8(data.iter().map(|&v| v as u8).collect()).unwrap()
        };
        if n < 0 {
            return Err(span(m[5], m[6]));
        }
        if n > 0 {
            return Ok(Schedule {
                scenario: dst[0] as _,
                seed: dst[1],
                commands: dst[2..n as usize]
                    .chunks_exact(6)
                    .map(|row| {
                        if row[0] == 15 {
                            // Private DurableState fields require the model's constructor.
                            let image = DurableState::from_text(&span(row[1], row[2]))
                                .expect("K validated checkpoint");
                            Command::RestoreFrom(Box::new(image))
                        } else {
                            unpack(row, &[])
                        }
                    })
                    .collect(),
            });
        }
        m.resize(crate::capacity::grow(m.len()), 0);
        dst.resize(crate::capacity::grow(dst.len()), 0);
    }
}

pub fn catalogue_replays() -> Result<Vec<(String, HostPolicy, Schedule, Schedule)>, String> {
    let mut result = vec![];
    let mut dst = vec![0; 256];
    let mut fields = [0; 4];
    for row in 0.. {
        loop {
            match ee_replay_row(row, &mut fields, &mut dst).unwrap() {
                0 => return Ok(result),
                1 => dst.resize(crate::capacity::grow(dst.len()), 0),
                2 => break,
                _ => return Err(policy(2)),
            }
        }
        let text = std::str::from_utf8(&dst[..fields[3] as usize]).unwrap();
        let (name, body) = text.split_at(fields[1] as usize);
        let (schedule, control) = body.split_at((fields[2] - fields[1]) as usize);
        result.push((
            name.to_owned(),
            [HostPolicy::Discard, HostPolicy::Keep][fields[0] as usize],
            decode(schedule)?,
            decode(control)?,
        ));
    }
    unreachable!()
}
pub fn schedules(prepared: &Prepared, bound: usize) -> Vec<Schedule> {
    let mut dst = vec![0; 65536];
    let mut m = vec![0; 1024];
    let mut obs = vec![0; 256];
    let mut abc = vec![0; 512];
    let end = loop {
        let n = ee_schedules(
            prepared.app as u32,
            bound.try_into().unwrap(),
            &mut dst,
            &mut m,
            &mut obs,
            &mut abc,
        )
        .unwrap();
        if n != 0 {
            break n as usize;
        }
        for v in [&mut dst, &mut m, &mut obs, &mut abc] {
            v.resize(crate::capacity::grow(v.len()), 0)
        }
    };
    let mut result = vec![];
    let mut p = 0;
    loop {
        let span = ee_schedule_span(&dst[..end], p).unwrap();
        if span == 0 {
            break;
        }
        let start = (span >> 32) as usize;
        p = span as u32;
        result.push(Schedule {
            scenario: prepared.subject_id(),
            seed: 0,
            commands: dst[start..p as usize]
                .chunks_exact(6)
                .map(|v| unpack(v, &[]))
                .collect(),
        });
    }
    result
}
fn unpack(row: &[u64], images: &[DurableState]) -> Command {
    let (a, b, c, d, e) = (row[1], row[2], row[3], row[4], row[5]);
    fn answer(tag: u64, n: u64) -> Answer {
        if tag == 0 {
            Answer::Value(n as i64)
        } else {
            Answer::Failed(n as u16)
        }
    }
    match row[0] {
        0 => Command::Call {
            owner: a,
            call: if b == 0 {
                Call::Posted
            } else {
                Call::Sync(SyncCall::ALL[b as usize - 1])
            },
            action: c as _,
        },
        1 => Command::Drain,
        2 => Command::Deliver {
            ticket: a,
            completion: Completion {
                sequence: b,
                answer: answer(c, d),
            },
        },
        3 => Command::ForeignDelivery {
            session: a,
            ticket: b,
            completion: Completion {
                sequence: c,
                answer: answer(d, e),
            },
        },
        4 => Command::Delay,
        5 => Command::Drop(a),
        6 => Command::Retire(a),
        7 => Command::Life {
            owner: a,
            life: [
                Life::Active,
                Life::HiddenKept,
                Life::HiddenPaused,
                Life::Inactive,
                Life::Retired,
            ][b as usize],
        },
        8 => Command::Create {
            parent: a,
            kind: [
                OwnerKind::Session,
                OwnerKind::Visit,
                OwnerKind::Component,
                OwnerKind::Argument,
            ][b as usize],
            key: c,
        },
        9 => Command::Suspend,
        10 => Command::Resume,
        11 => Command::Reload,
        12 => Command::RefuseNext,
        13 => Command::End,
        14 => Command::Restore,
        15 => Command::RestoreFrom(Box::new(images[a as usize].clone())),
        _ => panic!("command {row:?}"),
    }
}

// Return a static borrow of the selected immutable K bytes.
const SOURCES: &str = concat!(
    include_str!("../apps/counter.contract"),
    include_str!("../apps/durable-ordered.contract"),
    include_str!("../apps/durable.contract"),
    include_str!("../apps/mutation-refetch.contract"),
    include_str!("../apps/overlap.contract"),
    include_str!("../apps/refused-commit.contract"),
    include_str!("../apps/retired-reply.contract"),
    include_str!("../apps/subscription.contract"),
    include_str!("../apps/timer.contract"),
    include_str!("../apps/unrecoverable.contract"),
);

pub(crate) fn compile_plan(
    app: Fixture,
    parsed: Option<&contract_syntax::File>,
) -> Result<Plan, String> {
    let file = std::cell::OnceCell::new();
    let mut checked = None;
    let mut analysis = None;
    let mut plan = None;
    let mut error = None;
    let mut done = parsed.is_some() as u32;
    loop {
        let request = ee_prepare(app as _, done, error.is_some()).unwrap();
        match request {
            0 => return Ok(plan.unwrap()),
            1 => match contract_syntax::parse(Prepared::source(app)) {
                Ok(v) => {
                    assert!(file.set(v).is_ok())
                }
                Err(e) => error = Some(format!("{e:?}")),
            },
            2 => match contract_types::check(
                parsed.or(file.get()).unwrap(),
                contract_lower::tags::style,
            ) {
                Ok(v) => checked = Some(v),
                Err(e) => error = Some(format!("{e:?}")),
            },
            3 => match contract_analyze::check(checked.as_ref().unwrap()) {
                Ok(v) => analysis = Some(v),
                Err(e) => error = Some(format!("{e:?}")),
            },
            4 => match contract_lower::lower(
                checked.as_ref().unwrap(),
                analysis.as_ref().unwrap(),
                None,
            ) {
                Ok(v) => plan = Some(v),
                Err(e) => error = Some(format!("{e:?}")),
            },
            _ => return Err(error.unwrap()),
        }
        done = request;
    }
}
