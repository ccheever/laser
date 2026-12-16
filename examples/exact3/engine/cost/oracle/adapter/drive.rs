use super::*;
fn verdict(stage: u32, v: Verdict) {
    let code = match v {
        Verdict::Accepted => 0,
        Verdict::Queued => 1,
        Verdict::Idle => 2,
        _ => 3,
    };
    assert!(ffi::ec_verdict(stage, code).unwrap(), "{v:?}");
}
pub(crate) fn accepted(v: Verdict) {
    verdict(0, v)
}
pub(crate) fn find<E: Engine>(e: &mut E, id: &str) -> u32 {
    match e.sync(Question::Find { test_id: id.into() }).unwrap() {
        Answered::Node(Some(n)) => n,
        v => panic!("missing {id}: {v:?}"),
    }
}
pub(crate) fn event<E: Engine>(e: &mut E, v: Event) {
    let mut event = Some(v);
    for i in 0.. {
        match ffi::ec_event(i).unwrap() {
            u32::MAX => break,
            1 => verdict(1, e.post(event.take().unwrap())),
            stage => verdict(stage, e.run()),
        }
    }
}
pub(crate) fn work<E: Engine>(e: &mut E, method: &str, suffix: &str) -> E::Capability {
    let mut ws = e.take_work();
    let (m, u) = ws
        .first()
        .map(|w| (w.method.as_bytes(), w.url.as_bytes()))
        .unwrap_or_default();
    assert!(
        ffi::ec_work(
            ws.len().try_into().unwrap(),
            m,
            u,
            method.as_bytes(),
            suffix.as_bytes()
        )
        .unwrap(),
        "expected one {method} {suffix}: {ws:?}"
    );
    ws.pop().unwrap().capability
}
pub(crate) fn response(body: &[u8]) -> Reply {
    Reply::Response {
        status: 200,
        headers: vec![],
        body: body.to_vec(),
    }
}
fn label(op: u8) -> String {
    let mut buf = [0; 32];
    let n = ffi::ec_phase(op, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
fn argument(op: u8) -> String {
    let mut buf = [0; 64];
    let n = ffi::ec_argument(op, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
fn changes(r: &Revision) -> Vec<ffi::EcChange> {
    let mut rows: Vec<_> = r
        .nodes
        .iter()
        .map(|n| ffi::EcChange {
            key: n.node as u64,
            ..Default::default()
        })
        .collect();
    struct Visit<'a>(&'a Revision, &'a mut Vec<ffi::EcChange>);
    impl exact_scene::Visit for Visit<'_> {
        fn side<R: exact_scene::Side>(&mut self) {
            self.1
                .extend(R::rows(self.0).iter().map(|row| ffi::EcChange {
                    source: 1,
                    by_node: R::BY_NODE as u32,
                    key: row.key() as u64,
                    ..Default::default()
                }));
        }
    }
    exact_scene::each_side(&mut Visit(r, &mut rows));
    rows.extend(r.removals.iter().map(|r| ffi::EcChange {
        source: 2,
        table: r.table,
        key: r.key as u64,
        ..Default::default()
    }));
    rows
}

pub(crate) fn present<E: Engine>(e: &mut E, s: &mut Snapshot, sample: &mut Sample) {
    let mut state = [ffi::EcDrain {
        bytes: sample.bytes as u64,
        changed: sample.changed as u64,
        revisions: sample.revisions as u64,
        ..Default::default()
    }];
    let mut pubs = [0; 128];
    let mut ops = [0; 4];
    while ffi::ec_present(state[0].completed).unwrap() {
        let result = sample.phase(&label(b'V'), || e.take_revision().unwrap());
        let (bytes, rows) = result
            .as_ref()
            .map(|r| (r.size() as u64, changes(r)))
            .unwrap_or_default();
        let n = ffi::ec_drain(
            result.is_some(),
            sample.blocked,
            bytes,
            &rows,
            &mut vec![0; rows.len()],
            &mut vec![0; rows.len() * 2],
            &mut state,
            &mut pubs,
            &mut ops,
        )
        .unwrap();
        if n == 0 {
            let [v] = state;
            sample.bytes = v.bytes as usize;
            sample.changed = v.changed as usize;
            sample.revisions = v.revisions as usize;
            sample
                .publications
                .extend(pubs[..v.count as usize].iter().map(|&x| x as usize));
            return;
        }
        for step in &ops[..n as usize] {
            match step {
                b'a' => s.apply(result.as_ref().unwrap()).unwrap(),
                b'k' => {
                    let again = sample.phase(&label(b'K'), || e.take_revision().unwrap());
                    assert_eq!(
                        ffi::ec_batch(again.is_some(), true, true, 0, 0, &mut [0; 3]).unwrap(),
                        0,
                        "a take before its acknowledgement"
                    );
                }
                b'c' => {
                    let h = &result.as_ref().unwrap().header;
                    sample.phase(&label(b'A'), || {
                        accepted(e.acknowledge(Acknowledgement::new(
                            h.session,
                            h.revision,
                            h.generation,
                        )))
                    });
                }
                b'f' => sample.frames.push((s.tables(), e.url())),
                _ => unreachable!(),
            }
        }
    }
    panic!("publication never settles; bound the fill");
}

#[cfg(test)]
pub(crate) fn listed<E: Engine>(e: &mut E, s: &mut Snapshot, body: &[u8]) {
    e.open(&argument(b'o')).unwrap();
    let c = work(e, "GET", &argument(b'g'));
    accepted(e.deliver(&c, response(body)));
    present(e, s, &mut Sample::default());
}
fn list(n: usize, mode: u32) -> Vec<u8> {
    let mut d = vec![0; 2 + n * 48];
    let len = ffi::ec_bodies(n.try_into().unwrap(), mode, &mut d).unwrap();
    assert_ne!(len, u32::MAX);
    d.truncate(len as usize);
    d
}
#[cfg(test)]
pub(crate) fn bodies(n: usize, changed: bool) -> Vec<u8> {
    list(n, changed as u32)
}
pub fn rows_plan() -> Vec<u8> {
    let mut bytes = vec![0; 2048];
    let n = ffi::ec_rows_plan(&mut bytes).unwrap();
    assert_ne!(n, u32::MAX);
    bytes.truncate(n as usize);
    bytes
}
pub fn rows_run<E: Engine>(e: E, n: usize, turn: usize) -> Sample {
    let mut ops = [0; 64];
    let len = ffi::ec_rows_run(turn.try_into().unwrap(), &mut ops).unwrap();
    drive(e, n, turn, false, &ops[..len as usize])
}
pub fn run<E: Engine>(e: E, n: usize, turn: usize) -> Sample {
    run_with(e, n, turn, false)
}
pub fn run_with<E: Engine>(e: E, n: usize, turn: usize, blocked: bool) -> Sample {
    let mut ops = [0; 64];
    let len = ffi::ec_run(turn.try_into().unwrap(), &mut ops).unwrap();
    drive(e, n, turn, blocked, &ops[..len as usize])
}
fn name(kind: u32, s: &str) -> String {
    let mut d = vec![0; s.len() + 16];
    let n = ffi::ec_name(kind, s.as_bytes(), &mut d).unwrap();
    assert_ne!(n, u32::MAX);
    d.truncate(n as usize);
    String::from_utf8(d).unwrap()
}
fn finish(sample: &mut Sample, turns: Vec<Turn>) {
    let mut counts = [0; 2];
    for t in turns {
        assert!(ffi::ec_finish(
            t.reads.len().try_into().unwrap(),
            t.writes.len().try_into().unwrap(),
            &mut counts
        )
        .unwrap());
        for r in t.reads {
            let kind = match r.kind {
                ReadKind::State => 0,
                ReadKind::Derive => 1,
                ReadKind::Resource => 2,
                ReadKind::Mutation => 3,
                ReadKind::Param => 4,
            };
            sample.read_names.push(name(kind, &r.name));
        }
        for w in t.writes {
            sample.write_names.push(name(5, &w.slot));
        }
    }
    [sample.reads, sample.writes] = counts.map(|v| v as usize);
}

pub(crate) fn text_column<'a>(texts: impl Iterator<Item = &'a str>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for t in texts {
        bytes.extend(u32::try_from(t.len()).unwrap().to_le_bytes());
        bytes.extend(t.as_bytes());
    }
    bytes
}

// The interpreter holds the non-Copy engine ticket and scene references.
// K determines which calls share a bracket, including the intervening drains.
fn drive<E: Engine>(mut e: E, n: usize, turn: usize, blocked: bool, ops: &[u8]) -> Sample {
    let mut s = Snapshot::default();
    let mut sample = Sample {
        blocked,
        ..Sample::default()
    };
    let mut ticket = None;
    let mut node = 0;
    let mut from = 0;
    let mut replies: Vec<_> = ops
        .iter()
        .map(|op| match ffi::ec_reply_kind(*op).unwrap() {
            0 => None,
            4 => Some(response(argument(*op).as_bytes())),
            kind => Some(response(&list(n, kind - 1))),
        })
        .collect();
    let mut cursor = [0; 4];
    loop {
        match ffi::ec_next(ops, &mut cursor).unwrap() {
            0 => break,
            1 => (),
            _ => panic!("invalid cost phase"),
        }
        let [_, start, end, phase] = cursor;
        let requests = &ops[start as usize..end as usize];
        let step = requests[0];
        if step == b'z' || step == b'v' {
            if step == b'z' {
                present(&mut e, &mut s, &mut Sample::default())
            } else {
                present(&mut e, &mut s, &mut sample)
            }
            continue;
        }
        if step == b'n' || step == b'w' {
            sample.texts = s
                .tables()
                .sides
                .texts
                .values()
                .map(|(_, t)| t.clone())
                .collect();
            if step == b'n' {
                finish(&mut sample, e.turns(from));
                sample.url = e.url();
            } else {
                let texts = text_column(sample.texts.iter().map(String::as_str));
                assert_eq!(
                    ffi::ec_witness(turn as u32, n as u32, 0, sample.changed as u64, &texts)
                        .unwrap(),
                    0
                );
            }
            continue;
        }
        let mut invoke = || {
            for (offset, &op) in requests.iter().enumerate() {
                match op {
                    b'o' => {
                        e.open(&argument(op)).unwrap();
                    }
                    b'g' | b'd' | b'h' | b'm' => {
                        let mut d = [0; 5];
                        let len = ffi::ec_method(op, &mut d).unwrap();
                        ticket = Some(work(
                            &mut e,
                            std::str::from_utf8(&d[..len as usize]).unwrap(),
                            &argument(op),
                        ));
                    }
                    b'l' | b'x' | b'y' | b'i' | b'j' => accepted(e.deliver(
                        &ticket.take().unwrap(),
                        replies[start as usize + offset].take().unwrap(),
                    )),
                    b'r' | b's' | b't' | b'f' => node = find(&mut e, &argument(op)),
                    b'p' => event(&mut e, Event::Press { node }),
                    b'e' => event(
                        &mut e,
                        Event::Text {
                            node,
                            text: argument(op),
                        },
                    ),
                    b'b' => event(&mut e, Event::Back),
                    b'a' => from = e.next_turn_index(),
                    _ => unreachable!(),
                }
            }
        };
        if phase != 0 {
            sample.phase(&label(phase as u8), invoke)
        } else {
            invoke()
        }
    }
    sample
}

#[cfg(test)]
pub(crate) fn press<E: Engine>(e: &mut E, id: &str) {
    let node = find(e, id);
    event(e, Event::Press { node });
}
