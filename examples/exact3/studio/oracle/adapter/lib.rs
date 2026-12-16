use api::{
    Board as Shown, Bounds, Card, Code, Input, Made, Op, Preview, Read, Refused, Reply, Said,
    Scenario, Seen, Studio,
};
use exact_engine_api::FailureKind;
use exact_session_host::{Answered, Completion, Host, Record, Verdict, Work};
pub use exact_session_host::{Copy, Hosts};
pub use exact_studio_api as api;
use std::path::{Path, PathBuf};
use std::sync::{
    mpsc::{channel, Receiver, Sender},
    Arc,
};
use std::time::Duration;

include!(concat!(env!("K_ABI"), "/studio.rs"));
#[allow(dead_code)]
mod slots {
    include!(concat!(env!("K_ABI"), "/slots.rs"));
}
use slots::*;
mod io;
mod loans;
mod worker;
use io::{refuse, revision, text};
use worker::{interaction, launch, preview};

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    None,
    EagerDeclare,
    StaleMarkedCurrent,
    EditOneCopy,
    PastBound,
    RefreshStaysLive,
}

struct Slot {
    scenario: Scenario,
    copy: Option<Copy>,
    preview: Option<Made>,
    failure: Option<String>,
}
struct Done {
    at: usize,
    generation: u64,
    revision: u64,
    made: Result<Made, Refused>,
    kept: Option<Copy>,
}
pub struct Board {
    app: PathBuf,
    scratch: PathBuf,
    launcher: Arc<Hosts>,
    channel: (Sender<Done>, Receiver<Done>),
    design: String,
    slots: Vec<Slot>,
    state: Vec<u64>,
    #[cfg(test)]
    fault: Fault,
    #[cfg(test)]
    kept: Vec<Copy>,
}
fn close(mut c: Copy) {
    let _ = c.send(Record::Close);
}
fn fits(n: usize) -> bool {
    ffi::studio_fits(n as u64).unwrap()
}
fn index(n: u64) -> usize {
    // Slot indices and counts can only originate in this process's
    // usize-sized collections or in K's checked u32 layout.
    usize::try_from(n).expect("invalid carrier index")
}
type ReplyData = (u64, u64, u64, u64);
fn step(b: &mut [u64], (x, y, z, w): ReplyData, a: &str, other: &str) -> u32 {
    if !fits(a.len()) || !fits(other.len()) {
        if matches!(b[SB_PC], 11 | 14) {
            let (left, right) = loans::compare(a.as_bytes(), other.as_bytes());
            return ffi::studio_call(b, x, y, z, w, left, right).unwrap();
        }
        let n = ffi::studio_key_size(a.len() as u64).unwrap();
        return ffi::studio_call(b, x, y, z, w, &a.as_bytes()[..n as usize], &[]).unwrap();
    }
    ffi::studio_call(b, x, y, z, w, a.as_bytes(), other.as_bytes()).unwrap()
}
fn ack(b: &mut [u64], x: u64) -> u32 {
    step(b, (x, 0, 0, 0), "", "")
}

impl Board {
    pub fn new(
        app: &Path,
        scratch: &Path,
        launcher: Arc<Hosts>,
        bounds: Bounds,
    ) -> Result<Self, Refused> {
        let mut state = vec![0; index(ffi::studio_size(0).unwrap())];
        let r = revision(app);
        if !ffi::studio_new(
            &mut state,
            bounds.live as u64,
            bounds.refreshes as u64,
            r.as_deref().unwrap_or("").as_bytes(),
        )
        .unwrap()
        {
            return Err(refuse(5, "", "", &r.unwrap_err(), 0));
        }
        Ok(Self {
            app: app.into(),
            scratch: scratch.into(),
            launcher,
            channel: channel(),
            design: r.unwrap(),
            slots: vec![],
            state,
            #[cfg(test)]
            fault: Fault::None,
            #[cfg(test)]
            kept: vec![],
        })
    }
    fn dir(&self) -> PathBuf {
        let _ = std::fs::create_dir_all(&self.scratch);
        self.scratch
            .join(text(18, false, "", "", "", self.state[SB_SERIAL]))
    }
    fn drive(&mut self, op: Option<Op>) -> Result<Option<Said>, Refused> {
        #[cfg(not(test))]
        let fault = 0;
        #[cfg(test)]
        let fault = self.fault as u64;
        let (tag, arg) = match &op {
            Some(Op::Declare(v)) => (1, v.len() as u64),
            Some(Op::Select(_)) => (2, 0),
            Some(Op::Deselect(_)) => (3, 0),
            Some(Op::Input { .. }) => (4, 0),
            Some(Op::Edit { .. }) => (5, 0),
            Some(Op::Tick { wait_ms }) => (6, *wait_ms),
            Some(Op::Read) => (7, 0),
            None => (8, 0),
        };
        let name = match &op {
            Some(Op::Select(n) | Op::Deselect(n) | Op::Input { scenario: n, .. }) => n.as_str(),
            _ => "",
        };
        let batch = match &op {
            Some(Op::Declare(v)) => v.as_slice(),
            _ => &[],
        };
        let mut cards = vec![];
        let mut taken = vec![];
        let mut replies = vec![];
        let mut started = vec![];
        let mut finished = vec![];
        let mut message = String::new();
        let mut made = None;
        let mut acquired = None;
        let mut publication = 0;
        let mut done = None;
        let mut pc = step(&mut self.state, (tag, arg, fault, 0), "", "");
        loop {
            let at = index(self.state[SB_AT]);
            let scan = index(self.state[SB_SCAN]);
            let mut x = 0;
            match pc {
                0 => {
                    return Ok(Some(Said::Board(Shown {
                        design: self.design.clone(),
                        bounds: Bounds {
                            live: index(self.state[SB_LIMIT]),
                            refreshes: index(self.state[SB_BOUND]),
                        },
                        cards,
                    })))
                }
                1 => {
                    return Ok(Some(Said::Edited {
                        design: self.design.clone(),
                        copies: taken,
                    }))
                }
                2 => {
                    return Ok(Some(Said::Ticked {
                        started,
                        finished,
                        running: index(self.state[SB_BUSY]),
                    }))
                }
                3 => return Ok(None),
                10 => {
                    let f = self.state[SB_FLAGS];
                    let slot = &self.slots[at];
                    cards.push(Card {
                        name: slot.scenario.name.clone(),
                        host: slot.scenario.host.clone(),
                        live: f & 1 != 0,
                        refreshing: f & 2 != 0,
                        current: f & 4 != 0,
                        preview: (f & 16 != 0).then(|| slot.preview.clone().unwrap()),
                        refused: (f & 8 != 0).then(|| slot.failure.clone().unwrap()),
                    });
                }
                11 => {
                    let other = if scan < self.slots.len() {
                        &self.slots[scan].scenario
                    } else {
                        &batch[scan - self.slots.len()]
                    };
                    pc = step(&mut self.state, (0, 0, 0, 0), &batch[at].name, &other.name);
                    continue;
                }
                12 => {
                    let s = &batch[at];
                    x = self.launcher.carries(&s.host).into();
                }
                13 => {
                    let s = &batch[at];
                    self.slots.push(Slot {
                        scenario: s.clone(),
                        copy: None,
                        preview: s.cached.clone(),
                        failure: None,
                    });
                    pc = step(
                        &mut self.state,
                        (s.cached.is_some() as u64, 0, 0, 0),
                        s.cached.as_ref().map_or("", |m| &m.design),
                        "",
                    );
                    continue;
                }
                14 => {
                    pc = step(
                        &mut self.state,
                        (0, 0, 0, 0),
                        name,
                        &self.slots[at].scenario.name,
                    );
                    continue;
                }
                15 | 25 | 27 | 37 => close(self.slots[at].copy.take().unwrap()),
                16 | 17 | 26 => {
                    let result = match pc {
                        16 => {
                            let (r, c) = launch(
                                &self.launcher,
                                &self.slots[at].scenario,
                                &self.app,
                                &self.dir(),
                                1,
                                false,
                            );
                            acquired = c;
                            r
                        }
                        17 => {
                            let Some(Op::Input { input, .. }) = &op else {
                                unreachable!()
                            };
                            let slot = &mut self.slots[at];
                            interaction(slot.copy.as_deref_mut().unwrap(), &slot.scenario, input)
                        }
                        _ => {
                            let slot = &mut self.slots[at];
                            preview(slot.copy.as_deref_mut().unwrap(), &slot.scenario)
                        }
                    };
                    publication = ffi::studio_publication(pc).unwrap();
                    pc = step(
                        &mut self.state,
                        (result.is_ok() as u64, 0, 0, 0),
                        result.as_ref().map_or("", |m| &m.design),
                        "",
                    );
                    made = Some(result);
                    continue;
                }
                18 => message.push_str(&text(
                    17,
                    false,
                    &self.slots[scan].scenario.name,
                    "",
                    "",
                    self.state[SB_COUNT],
                )),
                19 | 28 => {
                    let slot = &mut self.slots[at];
                    slot.preview = Some(made.take().unwrap().unwrap());
                    slot.failure = None;
                    if publication & 1 != 0 {
                        slot.copy = acquired.take()
                    }
                    x = (publication >> 1).into();
                }
                20 => {
                    let Some(Op::Edit { token, value }) = &op else {
                        unreachable!()
                    };
                    let b = &mut self.state;
                    let slots = &mut self.slots;
                    replies.resize_with(slots.len(), || None);
                    let edited = contract::forma_params::edit_design_token(
                        &self.app.join("app.contract"),
                        token,
                        value,
                        |_, _| {
                            let mut ok = 1;
                            loop {
                                let event = ack(b, ok);
                                let i = index(b[SB_AT]);
                                match event {
                                    21 => {
                                        let r = slots[i]
                                            .copy
                                            .as_mut()
                                            .unwrap()
                                            .send(Record::set_token(token.clone(), value.clone()))
                                            .result;
                                        replies[i] = Some(match r {
                                            Ok(Answered::TokenSet(a)) => Ok(a),
                                            other => Err(format!("{other:?}")),
                                        });
                                        ok = replies[i].as_ref().unwrap().is_ok().into();
                                    }
                                    22 => return Ok(()),
                                    23 => {
                                        return Err(text(
                                            16,
                                            false,
                                            "",
                                            "",
                                            replies[i].as_ref().unwrap().as_ref().unwrap_err(),
                                            0,
                                        ))
                                    }
                                    _ => unreachable!(),
                                }
                            }
                        },
                    );
                    match edited {
                        Ok(_) => x = 1,
                        Err(e) => message = e,
                    }
                }
                24 => {
                    let r = revision(&self.app);
                    pc = step(
                        &mut self.state,
                        (0, 0, 0, 0),
                        r.as_deref().unwrap_or(""),
                        "",
                    );
                    match r {
                        Ok(d) => self.design = d,
                        Err(e) => message = e,
                    }
                    continue;
                }
                29 => taken.push((
                    self.slots[at].scenario.name.clone(),
                    replies[at].take().unwrap().unwrap(),
                )),
                30 | 32 | 33 | 34 | 38 => {
                    let next = match pc {
                        32 | 34 => self.channel.1.try_recv().ok(),
                        _ => self
                            .channel
                            .1
                            .recv_timeout(Duration::from_millis(if pc == 30 {
                                0
                            } else {
                                self.state[SB_ARG]
                            }))
                            .ok(),
                    };
                    if let Some(d) = next {
                        pc = step(
                            &mut self.state,
                            (
                                d.at as u64 + 1,
                                d.generation,
                                d.revision,
                                d.made.is_ok() as u64,
                            ),
                            d.made.as_ref().map_or("", |m| &m.design),
                            "",
                        );
                        done = Some(d);
                        continue;
                    }
                }
                31 => {
                    let sc = self.slots[at].scenario.clone();
                    started.push(sc.name.clone());
                    let (generation, revision, keep) = (
                        self.state[SB_GEN],
                        self.state[SB_REV],
                        self.state[SB_FLAGS] != 0,
                    );
                    let (hosts, app, dir, tx) = (
                        self.launcher.clone(),
                        self.app.clone(),
                        self.dir(),
                        self.channel.0.clone(),
                    );
                    std::thread::spawn(move || {
                        let (made, kept) = launch(&hosts, &sc, &app, &dir, 2, keep);
                        let _ = tx.send(Done {
                            at,
                            generation,
                            revision,
                            made,
                            kept,
                        });
                    });
                }
                35 | 36 | 41 => {
                    let d = done.take().unwrap();
                    #[cfg(test)]
                    self.kept.extend(d.kept);
                    #[cfg(not(test))]
                    drop(d.kept);
                    let slot = &mut self.slots[at];
                    match pc {
                        35 => {
                            slot.preview = Some(d.made.unwrap());
                            slot.failure = None;
                        }
                        36 => slot.failure = Some(d.made.unwrap_err().message),
                        _ => {}
                    }
                }
                42 => finished.push(self.slots[at].scenario.name.clone()),
                39 => {
                    let _ = std::fs::remove_dir_all(&self.scratch);
                }
                40 => {
                    for slot in &mut self.slots {
                        if let Some(m) = &mut slot.preview {
                            m.design = self.design.clone();
                        }
                    }
                }
                101 | 104 => {
                    return Err(refuse(pc - 100, name, "", &message, self.state[SB_LIMIT]))
                }
                102 | 103 => return Err(refuse(pc - 100, &batch[at].name, &batch[at].host, "", 0)),
                105 => return Err(made.take().unwrap().unwrap_err()),
                106 => return Err(refuse(6, "", "", &message, 0)),
                108 => return Err(refuse(19, "", "", "", 0)),
                107 => {
                    let size = self.state[SB_FLAGS];
                    self.state.resize(size.try_into().unwrap(), 0);
                    pc = step(&mut self.state, (tag, arg, fault, 0), "", "");
                    continue;
                }
                _ => unreachable!("board {pc}"),
            }
            pc = ack(&mut self.state, x);
        }
    }
}
impl Studio for Board {
    fn call(&mut self, op: Op) -> Result<Said, Refused> {
        self.drive(Some(op)).map(Option::unwrap)
    }
}
impl Drop for Board {
    fn drop(&mut self) {
        self.drive(None).unwrap();
    }
}

#[cfg(test)]
#[path = "../tests/board.rs"]
mod tests;
