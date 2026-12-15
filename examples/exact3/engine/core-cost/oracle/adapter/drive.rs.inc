use crate::k::*;
impl Op {
    pub(crate) fn tag(self) -> (u32, u32) {
        match self {
            Op::Boot => (0, 0),
            Op::Press(i) => (1, i as u32),
            Op::Equal => (2, 0),
            Op::One(i) => (3, i as u32),
            Op::All => (4, 0),
            Op::Insert(i) => (5, i as u32),
            Op::Remove(i) => (6, i as u32),
            Op::Move => (7, 0),
            Op::Scroll => (8, 0),
            Op::Parent => (9, 0),
        }
    }
    pub(crate) fn row(n: usize, i: u32) -> (u64, Self) {
        let t = cc_row(n.try_into().unwrap(), i).unwrap();
        let k = (t >> 32) as usize;
        let op = match (t >> 8) & 255 {
            0 => Op::Boot,
            1 => Op::Press(k),
            2 => Op::Equal,
            3 => Op::One(k),
            4 => Op::All,
            5 => Op::Insert(k),
            6 => Op::Remove(k),
            7 => Op::Move,
            8 => Op::Scroll,
            9 => Op::Parent,
            _ => panic!(),
        };
        (t, op)
    }
    pub(crate) fn named(self, n: usize, s: u32) -> String {
        let (op, at) = self.tag();
        let mut d = [0; 64];
        let len = cc_name(s, op, at, n.try_into().unwrap(), &mut d).unwrap();
        String::from_utf8(d[..len as usize].to_vec()).unwrap()
    }
    pub fn name(self, n: usize) -> String {
        self.named(n, 0)
    }
    pub fn matrix(n: usize) -> Vec<Self> {
        (0..16).map(|i| Self::row(n, i).1).collect()
    }
}
pub fn body(n: usize, op: Op) -> Vec<u8> {
    let mut d = vec![0; 48 * (n + 1) + 2];
    let (tag, at) = op.tag();
    let len = cc_body(n.try_into().unwrap(), tag, at, &mut d).unwrap();
    assert_ne!(len, u32::MAX);
    d.truncate(len as usize);
    d
}
pub(crate) fn reading(v: &[(String, u64)], checks:u32) -> Vec<u64> {
    let k: Vec<_> = v
        .iter()
        .map(|(s, _)| cc_phase(s.as_bytes()).unwrap())
        .collect();
    let amounts: Vec<_> = v.iter().map(|(_, n)| *n).collect();
    let mut d = vec![0; 10 + 2 * k.len()];
    let n = cc_reading_mode(if cfg!(debug_assertions) {checks} else {0}, &k, &amounts, &mut d).unwrap();
    assert!(n!=u32::MAX-1,"attempt to add with overflow");
    assert_ne!(n, u32::MAX);
    d.truncate(n as usize);
    d
}
pub fn total(v: &[(String, u64)]) -> u64 {
    reading(v,2)[7]
}
pub fn by_kind(v: &[(String, u64)]) -> serde_json::Value {
    let d = reading(v,1);
    let mut obj=serde_json::Map::new();
    for i in 0..6 {
        let mut key=[0;16];
        let n=cc_kind_field(&d,i,&mut key).unwrap();
        assert_ne!(n,u32::MAX);
        if n>0 {
            obj.insert(std::str::from_utf8(&key[..n as usize]).unwrap().into(),d[i as usize].into());
        }
    }
    serde_json::Value::Object(obj)
}
pub fn cheapest(v: &[Sample]) -> Vec<(String, u64)> {
    let mut p: Vec<Vec<_>> = v
        .iter()
        .map(|s| {
            s.phases
                .iter()
                .map(|(s, n)| (s.clone(), instructions(n)))
                .collect()
        })
        .collect();
    let charges: Vec<_> = p.iter().map(|r| total(r)).collect();
    p.swap_remove(cc_minimum(&charges, 0).unwrap() as usize)
}
pub fn present<E: Engine>(e: &mut E, snapshot: &mut Snapshot, s: &mut Sample, o: &Options<E>) {
    let mut step = 0;
    let mut attempts = 0;
    let mut r = None;
    let mut revision = false;
    loop {
        step = cc_present(
            step,
            attempts,
            o.layout.is_some(),
            o.blocked,
            o.frames,
            revision,
        )
        .unwrap();
        match step {
            0 => return,
            1 => phase(s, "layout", || o.layout.unwrap()(e)),
            2 => {
                attempts += 1;
                r = phase(s, "take", || e.take_revision().unwrap());
                revision = r.is_some();
                s.publications.push(r.as_ref().map_or(0, changed));
            }
            3 => {
                let x = r.as_ref().unwrap();
                let mut totals = [s.bytes as u64, s.changed as u64, s.revisions as u64];
                let success = cc_publish_mode(
                    cfg!(debug_assertions),
                    x.size() as u64,
                    *s.publications.last().unwrap() as u64,
                    &mut totals
                )
                .unwrap();
                s.bytes = totals[0].try_into().unwrap();
                s.changed = totals[1].try_into().unwrap();
                s.revisions = totals[2].try_into().unwrap();
                assert!(success, "attempt to add with overflow");
                phase(s, APPLICATION, || snapshot.apply(x).unwrap());
            }
            4 => {
                let h = r.take().unwrap().header;
                phase(s, "acknowledge", || {
                    accepted(e.acknowledge(Acknowledgement::new(
                        h.session,
                        h.revision,
                        h.generation,
                    )))
                });
            }
            5 => s.frames.push((snapshot.tables(), e.url())),
            6 => {
                revision = phase(s, BLOCKED, || e.take_revision().unwrap()).is_some();
                if !revision {
                    s.publications.push(0)
                }
            }
            7 => panic!("publication never settles; bound the fill"),
            _ => panic!("a take before its acknowledgement"),
        }
    }
}
struct Host<E: Engine> {
    e: E,
    scene: Snapshot,
    cap: Option<E::Capability>,
    node: u32,
    from: u64,
    s: Sample,
    pending: Option<Sample>,
    results: Vec<Sample>,
    charges: Vec<u64>,
}
impl<E: Engine> Host<E> {
    fn new(e: E) -> Self {
        Self {
            e,
            scene: Snapshot::default(),
            cap: None,
            node: 0,
            from: 0,
            s: Sample::default(),
            pending: None,
            results: vec![],
            charges: vec![],
        }
    }
    fn execute(
        &mut self,
        n: usize,
        op: Op,
        family: u32,
        kind: u32,
        setup: bool,
        k: usize,
        last: bool,
        o: &Options<E>,
        mut observe: impl FnMut(&str, &E),
    ) {
        let mut code = [0; 64];
        let count = cc_drive(family, kind, setup, k % 2 != 0, last, &mut code).unwrap();
        let e = &mut self.e;
        let s = &mut self.s;
        let snap = &mut self.scene;
        let mut data = vec![];
        let base = br#"{"id":1,"title":"Note 1"}"#;
        let title = if k % 2 == 0 {
            br#"{"id":1,"title":"Note 1x"}"#.as_slice()
        } else {
            base
        };
        let index = op.tag().1;
        let scroll = |node, action| Event::Scroll {
            node,
            motion: ScrollMotion::By(cc_scroll(family, n as u32, action).unwrap()),
            position: None,
        };
        for &cmd in &code[..count as usize] {
            let node = self.node;
            let press = Event::Press { node };
            match cmd {
                b'o' => {
                    e.open("/").unwrap();
                }
                b'g' => self.cap = Some(work(e, "GET", "/notes")),
                b'p' => self.cap = Some(work(e, "PATCH", "/refresh")),
                b'y' => self.cap = Some(work(e, "PATCH", "/notes/1")),
                b'd' => self.cap = Some(work(e, "GET", "/notes/1")),
                b'a' => accepted(e.deliver(&self.cap.take().unwrap(), response(base))),
                b'l' => {
                    accepted(e.deliver(&self.cap.take().unwrap(), response(&body(n, Op::Boot))))
                }
                b'c' => data = body(n, op),
                b'n' | b't' => {
                    data = body(n, if cmd == b'n' { Op::Boot } else { op });
                    s.body_bytes = data.len();
                }
                b'q' => accepted(e.deliver(&self.cap.take().unwrap(), response(&data))),
                b's' if family == 4 => {
                    let mut r = None;
                    let mut step = 0;
                    loop {
                        step = cc_drain(step, r.is_some()).unwrap();
                        match step {
                            0 => break,
                            1 => r = e.take_revision().unwrap(),
                            2 => {
                                snap.apply(r.as_ref().unwrap()).unwrap();
                            }
                            3 => {
                                let h = r.take().unwrap().header;
                                accepted(e.acknowledge(Acknowledgement::new(
                                    h.session,
                                    h.revision,
                                    h.generation,
                                )));
                            }
                            _ => panic!(),
                        }
                    }
                }
                b's' => settle(e, snap),
                b'1' => self.node = find(e, "row-1"),
                b'r' => self.node = find(e, &format!("row-{}", index + 1)),
                b'u' => self.node = find(e, "relabel"),
                b'w' => self.node = find(e, "window"),
                b'f' => self.node = find(e, "refresh"),
                b'v' => self.node = find(e, "title"),
                b'z' => self.node = find(e, "save"),
                b'!' => event(e, press),
                b'b' => event(e, Event::Back),
                b'x' | b'i' => event(
                    e,
                    Event::Text {
                        node,
                        text: if cmd == b'x' { "Note 1x" } else { "Note 1" }.into(),
                    },
                ),
                b'm' => event(e, scroll(node, 0)),
                b'j' => self.from = e.turns(0).len() as u64,
                b'h' => assert_eq!(
                    scrolled(e, self.from),
                    Some(cc_scroll(family, n as u32, 2).unwrap()),
                    "the offset the scroll reached"
                ),
                b'K' => keep_setup(e, snap, s, o),
                b'O' => observe("", e),
                b'0' => observe("open", e),
                b'2' => observe("list-reply", e),
                b'3' => observe("press", e),
                b'4' => observe("type", e),
                b'5' => observe("back", e),
                b'B' => {
                    let bytes = body(n, Op::Boot);
                    if family == 8 {
                        s.body_bytes = bytes.len();
                    }
                    let reply = response(&bytes);
                    phase(s, "open+list-reply", || {
                        e.open("/").unwrap();
                        let cap = work(e, "GET", "/notes");
                        accepted(e.deliver(&cap, reply));
                    });
                }
                b'A' => phase(s, "press", || event(e, press)),
                b'G' => phase(s, "back", || event(e, Event::Back)),
                b'C' => phase(s, "scroll", || event(e, scroll(node, 1))),
                b'X' => phase(s, "window-exchange", || event(e, scroll(node, 1))),
                b'T' | b'I' => {
                    let input = Event::Text {
                        node,
                        text: if cmd == b'T' { "Note 1x" } else { "Note 1" }.into(),
                    };
                    let input = if family == 2 {
                        input
                    } else {
                        shown(snap, node, input)
                    };
                    phase(s, "type", || event(e, input));
                }
                b'L' => {
                    let reply = response(&data);
                    let c = self.cap.take().unwrap();
                    phase(s, "list-reply", || accepted(e.deliver(&c, reply)));
                }
                b'P' => present(e, snap, s, o),
                b'U' | b'W' => {
                    let input = shown(snap, node, press);
                    phase(s, if cmd == b'U' { "press" } else { "shown" }, || {
                        event(e, input)
                    });
                }
                b'R' => {
                    if let Some(mut pending) = self.pending.take() {
                        pending.phases.append(&mut s.phases);
                        *s = pending;
                    } else if kind == 2 {
                        *s = Sample::default();
                        continue;
                    }
                    self.charges.push(total(
                        &std::mem::take(s)
                            .phases
                            .into_iter()
                            .map(|(n, c)| (n, instructions(&c)))
                            .collect::<Vec<_>>(),
                    ));
                }
                b'D' => self.pending = Some(std::mem::take(s)),
                b'H' => {
                    let input = shown(
                        snap,
                        node,
                        Event::Text {
                            node,
                            text: "x".into(),
                        },
                    );
                    assert_eq!(
                        phase(s, "shown-read", || (e.post(input), e.run())),
                        (Verdict::Queued, Verdict::CommitRefused)
                    );
                }
                b'Q' => self.results.push(std::mem::take(s)),
                b'E' | b'S' => {
                    let input = shown(snap, node, press);
                    let (label, m) = if cmd == b'E' {
                        ("press", "GET")
                    } else {
                        ("send", "PATCH")
                    };
                    self.cap = Some(phase(s, label, || {
                        event(e, input);
                        work(e, m, "/notes/1")
                    }));
                }
                b'F' => {
                    let reply = response(base);
                    s.body_bytes = base.len();
                    phase(s, "detail-reply", || {
                        accepted(e.deliver(&self.cap.take().unwrap(), reply))
                    });
                }
                b'M' => {
                    let reply = response(title);
                    s.body_bytes = title.len();
                    self.cap = Some(phase(s, "mutation-reply", || {
                        accepted(e.deliver(&self.cap.take().unwrap(), reply));
                        work(e, "GET", "/notes")
                    }));
                }
                b'N' => {
                    let bytes = crate::notes::list(n, k % 2 == 0);
                    s.body_bytes += bytes.len();
                    let reply = response(&bytes);
                    phase(s, "refresh-reply", || {
                        accepted(e.deliver(&self.cap.take().unwrap(), reply))
                    });
                }
                _ => panic!("invalid K request {cmd}"),
            }
        }
    }
}
pub fn rows_op_with<E: Engine>(
    e: E,
    n: usize,
    op: Op,
    mut observe: impl FnMut(&E),
    o: &Options<E>,
) -> Sample {
    let mut h = Host::new(e);
    h.execute(n, op, 0, op.tag().0, false, 0, false, o, |_, e| observe(e));
    finish(h.e, h.scene, h.s)
}
pub fn window_exchange_op<E: Engine>(e: E, n: usize, o: &Options<E>) -> Sample {
    let mut h = Host::new(e);
    h.execute(n, Op::Boot, 1, 0, false, 0, false, o, |_, _| {});
    finish(h.e, h.scene, h.s)
}
pub fn notes_turn<E: Engine>(
    e: E,
    n: usize,
    step: NotesStep,
    mut observe: impl FnMut(&E),
) -> Sample {
    let mut h = Host::new(e);
    h.execute(
        n,
        Op::Boot,
        2,
        step as u32,
        false,
        0,
        false,
        &Options::default(),
        |_, e| observe(e),
    );
    finish(h.e, h.scene, h.s)
}
pub fn notes_reply<E: Engine>(e: E, n: usize, mut observe: impl FnMut(&E)) -> Sample {
    let mut h = Host::new(e);
    h.execute(
        n,
        Op::One(0),
        3,
        0,
        false,
        0,
        false,
        &Options::default(),
        |_, e| observe(e),
    );
    finish(h.e, h.scene, h.s)
}
pub fn notes_phases<E: Engine>(e: E, n: usize, mark: impl FnMut(&str, &E)) {
    Host::new(e).execute(
        n,
        Op::Boot,
        4,
        0,
        false,
        0,
        false,
        &Options::default(),
        mark,
    );
}
fn repeated<E: Engine>(e: E, n: usize, op: Op, times: usize, seconds: u64, f: u32) -> usize {
    let mut h = Host::new(e);
    let o = Options {
        frames: false,
        ..Default::default()
    };
    h.execute(n, op, f, op.tag().0, true, 0, false, &o, |_, _| {});
    let start = std::time::Instant::now();
    let mut done = 0;
    while cc_repeat(
        done as u64,
        times as u64,
        start.elapsed().as_secs(),
        seconds,
    )
    .unwrap()
    {
        h.execute(n, op, f, op.tag().0, false, done, false, &o, |_, _| {});
        h.s.phases.clear();
        h.s.frames.clear();
        done += 1;
    }
    done
}
pub fn repeat<E: Engine>(e: E, n: usize, op: Op, times: usize, seconds: u64) -> usize {
    repeated(e, n, op, times, seconds, 5)
}
pub fn type_repeatedly<E: Engine>(e: E, n: usize, times: usize, seconds: u64) -> usize {
    repeated(e, n, Op::Boot, times, seconds, 6)
}
pub fn consecutive<E: Engine>(e: E, n: usize, turn: Consecutive, times: usize) -> Vec<u64> {
    let (kind, op) = match turn {
        Consecutive::Press(i) => (0, Op::Press(i)),
        Consecutive::Type => (1, Op::Boot),
        Consecutive::Reply(i) => (2, Op::One(i)),
    };
    let mut h = Host::new(e);
    let o = Options {
        frames: false,
        ..Default::default()
    };
    let (mut setup,mut k)=(false,0);
    loop {
        let request=cc_cycle(false,kind,setup,k as u64,times as u64).unwrap();
        if request==0 {break}
        h.execute(n, op, 7, kind, request==1, k, request==4, &o, |_, _| {});
        if request==1 {setup=true} else {k+=1}
    }
    h.charges
}
pub fn notes_consecutive<E: Engine>(
    mut make: impl FnMut() -> E,
    n: usize,
    turn: NotesTurn,
    times: usize,
    keep: impl Fn(usize) -> bool,
) -> Vec<Sample> {
    let kind = turn as u32;
    let mut host = None;
    let mut results = vec![];
    let mut k=0;
    loop {
        let request=cc_cycle(true,kind,host.is_some(),k as u64,times as u64).unwrap();
        if request==0 {break}
        let mut h = host.take().unwrap_or_else(|| Host::new(make()));
        let o=if request==1 {Options::default()} else {
            Options {frames:keep(k),..Default::default()}
        };
        h.execute(n,Op::One(0),8,kind,request==1,k,false,&o,|_,_|{});
        if request!=1 {
            results.append(&mut h.results);
            k+=1;
        }
        if request!=3 {host=Some(h)}
    }
    results
}
