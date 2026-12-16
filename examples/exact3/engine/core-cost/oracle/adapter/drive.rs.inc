use crate::k::*;
impl Op {
    pub(crate) fn tag(self) -> (u32, u64) {
        match self {
            Op::Boot => (0, 0),
            Op::Press(i) => (1, i as u64),
            Op::Equal => (2, 0),
            Op::One(i) => (3, i as u64),
            Op::All => (4, 0),
            Op::Insert(i) => (5, i as u64),
            Op::Remove(i) => (6, i as u64),
            Op::Move => (7, 0),
            Op::Scroll => (8, 0),
            Op::Parent => (9, 0),
        }
    }
    pub(crate) fn row(n: usize, i: u32) -> (u64, Self) {
        let t = cc_row(4, i).unwrap();
        let checked = cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping))));
        let mut target = [0];
        assert!(cc_target(n as u64,t >> 32,checked,&mut target).unwrap(),
                "attempt to subtract with overflow");
        let k = target[0] as usize;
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
        let checked = cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping))));
        let len = cc_row_name(s, op, at, n as u64, checked, &mut d).unwrap();
        assert!(len != u32::MAX - 1, "attempt to add with overflow");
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
    let len = cc_body(n.try_into().unwrap(), tag, at.try_into().unwrap(), &mut d).unwrap();
    assert_ne!(len, u32::MAX);
    d.truncate(len as usize);
    d
}
pub(crate) fn reading(v: &[(String, u64)], checks: u32, changes: Option<usize>) -> Vec<u64> {
    let k: Vec<_> = v
        .iter()
        .map(|(s, _)| cc_phase(s[..s.floor_char_boundary(24)].as_bytes()).unwrap())
        .collect();
    let amounts: Vec<_> = v.iter().map(|(_, n)| *n).collect();
    let mut d = vec![0; 10 + 2 * k.len()];
    let checked = cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping))));
    let n = match changes {
        Some(count) => cc_reading_of(checked, count as u64, &k, &amounts, &mut d),
        None => cc_reading_mode(if checked { checks } else { 0 }, &k, &amounts, &mut d),
    }.unwrap();
    match u32::MAX - n {
        1 => panic!("attempt to add with overflow"),
        2 => panic!("no subject has a layout entry"),
        3 => assert_eq!(d[9] as usize, changes.unwrap(), "a count for each attempt"),
        _ => {}
    }
    assert_ne!(n, u32::MAX);
    d.truncate(n as usize);
    d
}
pub fn total(v: &[(String, u64)]) -> u64 {
    reading(v, 2, None)[7]
}
pub fn by_kind(v: &[(String, u64)]) -> serde_json::Value {
    let d = reading(v, 1, None);
    let mut obj = serde_json::Map::new();
    for i in 0..6 {
        let mut key = [0; 16];
        let n = cc_kind_field(&d, i, &mut key).unwrap();
        assert_ne!(n, u32::MAX);
        if n > 0 {
            obj.insert(
                std::str::from_utf8(&key[..n as usize]).unwrap().into(),
                d[i as usize].into(),
            );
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
    let mut state = [CCPresentation::default()];
    let mut name = [0; 19];
    let mut totals = [s.bytes as u64, s.changed as u64, s.revisions as u64];
    let mut r: Option<exact_scene::Revision> = None;
    let (mut revision, mut bytes, mut changes) = (false, 0, 0);
    loop {
        let step = cc_advance(
            o.layout.is_some(),
            o.blocked,
            o.frames,
            revision,
            cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping)))),
            bytes,
            changes,
            &mut state,
            &mut totals,
            &mut name,
        )
        .unwrap();
        if state[0].recorded != 0 {
            s.publications.push(state[0].changes as usize);
            s.bytes = totals[0] as usize;
            s.changed = totals[1] as usize;
            s.revisions = totals[2] as usize;
        }
        let label = std::str::from_utf8(&name[..state[0].label as usize]).unwrap();
        match step {
            0 => return,
            1 => phase(s, label, || o.layout.unwrap()(e)),
            2 => {
                r = phase(s, label, || e.take_revision().unwrap());
                revision = r.is_some();
                changes = r.as_ref().map_or(0, changed) as u64;
                bytes = r.as_ref().map_or(0, |x| x.size()) as u64;
            }
            3 => phase(s, label, || snapshot.apply(r.as_ref().unwrap()).unwrap()),
            4 => {
                let h = r.take().unwrap().header;
                phase(s, label, || {
                    accepted(e.acknowledge(Acknowledgement::new(
                        h.session,
                        h.revision,
                        h.generation,
                    )))
                });
            }
            5 => s.frames.push((snapshot.tables(), e.url())),
            6 => {
                revision = phase(s, label, || e.take_revision().unwrap()).is_some();
                changes = 0;
            }
            9 => panic!("attempt to add with overflow"),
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
        let mut rows = [CCRequest::default(); 64];
        let mut bytes = [0; 4096];
        let count = cc_plan(
            family,
            kind,
            n.try_into().unwrap(),
            op.tag().1.try_into().unwrap(),
            setup,
            k as u64,
            last,
            o.frames,
            self.pending.is_some(),
            &mut rows,
            &mut bytes,
        )
        .unwrap();
        let e = &mut self.e;
        let s = &mut self.s;
        let snap = &mut self.scene;
        let mut data = vec![];
        let text = |a: u32, b: u32| std::str::from_utf8(&bytes[a as usize..b as usize]).unwrap();
        for row in &rows[..count as usize] {
            let cmd = row.cmd;
            let label = text(row.start, row.label);
            let method = text(row.label, row.method);
            let path = text(row.method, row.path);
            let arg = text(row.path, row.end);
            let node = self.node;
            let press = Event::Press { node };
            let scroll = || Event::Scroll {
                node,
                motion: ScrollMotion::By(row.distance),
                position: None,
            };
            match cmd {
                b'-' => {}
                b'o' => {
                    e.open(arg).unwrap();
                }
                b'g' => self.cap = Some(work(e, method, path)),
                b'a' => accepted(e.deliver(&self.cap.take().unwrap(), response(arg.as_bytes()))),
                b'l' => {
                    accepted(e.deliver(&self.cap.take().unwrap(), response(&body(n, Op::Boot))))
                }
                b'c' => data = body(n, op),
                b'n' | b't' => {
                    data = body(n, if cmd == b'n' { Op::Boot } else { op });
                    s.body_bytes = data.len();
                }
                b'q' => accepted(e.deliver(&self.cap.take().unwrap(), response(&data))),
                b'J' => {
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
                b'r' => self.node = find(e, arg),
                b'!' => event(e, press),
                b'b' => event(e, Event::Back),
                b'x' => event(
                    e,
                    Event::Text {
                        node,
                        text: arg.into(),
                    },
                ),
                b'm' => event(e, scroll()),
                b'j' => self.from = e.turns(0).len() as u64,
                b'h' => assert_eq!(
                    scrolled(e, self.from),
                    Some(row.distance),
                    "the offset the scroll reached"
                ),
                b'K' => s.frames.push((snap.tables(), e.url())),
                b'O' => observe(label, e),
                b'B' | b'V' => {
                    let bytes = body(n, Op::Boot);
                    if cmd == b'V' {
                        s.body_bytes = bytes.len();
                    }
                    let reply = response(&bytes);
                    phase(s, label, || {
                        e.open(arg).unwrap();
                        let cap = work(e, method, path);
                        accepted(e.deliver(&cap, reply));
                    });
                }
                b'A' => phase(s, label, || event(e, press)),
                b'G' => phase(s, label, || event(e, Event::Back)),
                b'C' => phase(s, label, || event(e, scroll())),
                b'T' | b'I' => {
                    let input = Event::Text {
                        node,
                        text: arg.into(),
                    };
                    let input = if cmd == b'I' {
                        shown(snap, node, input)
                    } else {
                        input
                    };
                    phase(s, label, || event(e, input));
                }
                b'L' => {
                    let reply = response(&data);
                    let c = self.cap.take().unwrap();
                    phase(s, label, || accepted(e.deliver(&c, reply)));
                }
                b'P' => present(e, snap, s, o),
                b'U' => {
                    let input = shown(snap, node, press);
                    phase(s, label, || event(e, input));
                }
                b'Z' => *s = Sample::default(),
                b'R' => {
                    if let Some(mut pending) = self.pending.take() {
                        pending.phases.append(&mut s.phases);
                        *s = pending;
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
                            text: arg.into(),
                        },
                    );
                    assert_eq!(
                        phase(s, label, || (e.post(input), e.run())),
                        (Verdict::Queued, Verdict::CommitRefused)
                    );
                }
                b'Q' => self.results.push(std::mem::take(s)),
                b'E' => {
                    let input = shown(snap, node, press);
                    self.cap = Some(phase(s, label, || {
                        event(e, input);
                        work(e, method, path)
                    }));
                }
                b'F' => {
                    let reply = response(arg.as_bytes());
                    s.body_bytes = arg.len();
                    phase(s, label, || {
                        accepted(e.deliver(&self.cap.take().unwrap(), reply))
                    });
                }
                b'M' => {
                    let reply = response(arg.as_bytes());
                    s.body_bytes = arg.len();
                    self.cap = Some(phase(s, label, || {
                        accepted(e.deliver(&self.cap.take().unwrap(), reply));
                        work(e, method, path)
                    }));
                }
                b'N' | b'Y' => {
                    let bytes = crate::notes::list(n, cmd == b'N');
                    s.body_bytes += bytes.len();
                    let reply = response(&bytes);
                    phase(s, label, || {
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
    let (mut setup, mut k) = (false, 0);
    loop {
        let request = cc_cycle(false, kind, setup, k as u64, times as u64).unwrap();
        if request == 0 {
            break;
        }
        h.execute(n, op, 7, kind, request == 1, k, request == 4, &o, |_, _| {});
        if request == 1 {
            setup = true
        } else {
            k += 1
        }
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
    let mut k = 0;
    loop {
        let request = cc_cycle(true, kind, host.is_some(), k as u64, times as u64).unwrap();
        if request == 0 {
            break;
        }
        let mut h = host.take().unwrap_or_else(|| Host::new(make()));
        let o = if request == 1 {
            Options::default()
        } else {
            Options {
                frames: keep(k),
                ..Default::default()
            }
        };
        h.execute(
            n,
            Op::One(0),
            8,
            kind,
            request == 1,
            k,
            false,
            &o,
            |_, _| {},
        );
        if request != 1 {
            results.append(&mut h.results);
            k += 1;
        }
        if request != 3 {
            host = Some(h)
        }
    }
    results
}
