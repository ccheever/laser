//! Test-only fixtures supply the engine and scene. The reference layout
//! method is compiled from the original file with no edits.
#![allow(dead_code)]
extern crate self as exact_scene;
use exact_session::api::{
    Cited, Commit, Handler, How, Input, Issued, Recorded, Requested, Settled, Stated, Why, Written,
};
mod k {
    include!(env!("HISTORY_ABI"));
}
mod original {
    include!(env!("HISTORY_REF"));
}
#[path = "../src/state/layout.rs"]
mod layout;
mod linked_layout;
mod linked_queries;
mod record_linked;
mod record_stock;
mod replies_linked;
mod replies_stock;
thread_local! { static LOG:std::cell::RefCell<Vec<u8>>=std::cell::RefCell::default(); }
fn trace(v: u8) {
    LOG.with(|log| log.borrow_mut().push(v));
}
fn events() -> Vec<u8> {
    LOG.with(|log| log.take())
}

struct State<E> {
    engine: E,
}
impl<E> State<E> {
    fn absorb(&mut self, _: Option<()>) {
        trace(2)
    }
}
struct Mounted {
    node: Option<u32>,
    test_id: Option<String>,
}
enum Declaration {
    Slot,
}
enum Question {
    Find { test_id: String },
}
enum Answered {
    Node(Option<u32>),
}
trait Carries {
    fn sync(&mut self, q: Question) -> Result<Answered, ()>;
}
trait Resolved {
    fn resolved(&self) -> Result<Option<Frame>, String>;
}
trait Provenance {}
#[derive(Clone, Copy, Default)]
struct Frame {
    fields: [f32; 5],
    status: u32,
    baseline: bool,
    named: bool,
}
impl Frame {
    fn declared(&self, _: Declaration, _: &str) -> Option<String> {
        self.named.then(String::new)
    }
    fn window_frame(&self, _: u32) -> Option<(f32, f32, f32, f32)> {
        trace(5);
        let [x, y, w, h, _] = self.fields;
        (self.status != 4).then_some((x, y, w, h))
    }
    fn navigation_covered(&self, _: u32) -> bool {
        trace(6);
        self.status == 5
    }
    fn text_baseline(&self, _: u32) -> Option<f32> {
        trace(7);
        self.baseline.then_some(self.fields[4])
    }
}
impl Carries for Frame {
    fn sync(&mut self, _: Question) -> Result<Answered, ()> {
        trace(1);
        if self.status == 2 {
            Err(())
        } else {
            Ok(Answered::Node((self.status != 1).then_some(0)))
        }
    }
}
impl Resolved for Frame {
    fn resolved(&self) -> Result<Option<Frame>, String> {
        trace(3);
        Ok((self.status != 3).then_some(*self))
    }
}
impl Provenance for Frame {}
struct Producer(Frame);
impl Producer {
    fn new(_: u32, _: u32) -> Result<Self, String> {
        Ok(Self(Frame::default()))
    }
    fn walked(&mut self, f: Frame) -> Result<(), String> {
        trace(4);
        self.0 = f;
        Ok(())
    }
    fn snapshot(&self) -> &Frame {
        &self.0
    }
}

fn next(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s ^ (*s >> 29)
}

fn sample(i: u32, s: &mut u64) -> Vec<u8> {
    if i % 8192 == 0 {
        return [b"here/".to_vec(), vec![b'0'; 4096], b"12@3".to_vec()].concat();
    }
    if i % 17 == 0 {
        return vec![((i / 17) % 256) as u8];
    }
    if i % 23 == 0 {
        return vec![b'/', 0xf0, 0x80, b'@', 0xff];
    }
    let tokens = [
        "",
        "0",
        "+0",
        "-0",
        "-1",
        "4294967295",
        "4294967296",
        "18446744073709551615",
        "18446744073709551616",
        "1\n2",
        " +1",
        "３",
        "a\0b",
        "\u{301}",
        "@",
        "/",
        "'\"\\",
        "node ",
        "\t",
        "\u{10ffff}",
    ];
    let mut pick = || tokens[(next(s) as usize) % tokens.len()];
    let mut out = match i % 12 {
        0 => format!("node {}", pick()),
        1 => format!("here/{}@{}", pick(), pick()),
        2 => format!("{}/{}", pick(), pick()),
        3 => format!("{}@{}@{}", pick(), pick(), pick()),
        4 => format!("node +{}", next(s) as u32),
        5 => format!("{}/{}@{}", pick(), next(s), next(s)),
        6 => format!("+{}", next(s)),
        7 => format!("here/{}", next(s)),
        8 => format!("[{}[{}]\n{}]", pick(), pick(), pick()),
        9 => format!("{}/{}@{}", pick(), pick(), pick()),
        _ => pick().to_owned(),
    };
    if i % 11 == 0 {
        out.push(char::from_u32((next(s) % 0x110000) as u32).unwrap_or('\n'))
    }
    out.into_bytes()
}

fn text(tag: u32, value: u64, generation: u64, a: &str, b: &str, c: &str) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = k::ses_history_message(
            tag,
            value,
            generation,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            &mut dst,
        )
        .unwrap();
        let n = usize::try_from(n).unwrap();
        if n > dst.len() {
            dst.resize(n, 0);
            continue;
        }
        dst.truncate(n);
        return String::from_utf8(dst).unwrap();
    }
}

fn entry(turn: u64) -> Recorded {
    Recorded {
        turn,
        checkpoint: String::new(),
        input: Input::Back,
        arrival: None,
        handler: Handler::Absent,
        writes: vec![],
        issued: vec![],
        cancelled: vec![],
        completed: None,
        commit: Commit::Accepted,
        url: String::new(),
        revisions: Default::default(),
        mounted: vec![],
        unmounted: vec![],
    }
}
fn record_case(i: u32, s: &mut u64, raw: &[u8]) {
    let special = [
        0,
        0x8000000000000000,
        1,
        0x8000000000000001,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8aaaabbbbcccc,
        0x7fefffffffffffff,
    ];
    let bits = if i < special.len() as u32 {
        special[i as usize]
    } else {
        next(s)
    };
    assert_eq!(
        text(12, bits, 0, "", "", ""),
        f64::from_bits(bits).to_string(),
        "case {i} float {bits:016x}"
    );
    let q = k::ses_why(b"here", raw).unwrap();
    let valid = std::str::from_utf8(raw);
    let expect = valid
        .map(|v| original::subject(v, "here"))
        .unwrap_or((4, 0, 0, 0, 0));
    assert_eq!(
        (q.tag, q.start, q.foreign, q.id, q.generation),
        expect,
        "case {i} {raw:?}"
    );
    if valid.is_err() {
        assert_eq!(
            k::ses_history_message(59, 0, 0, raw, b"", b"", &mut [0; 8]).unwrap(),
            -2,
            "{i} {raw:?}"
        );
    }
    let path = valid.unwrap_or("fallback");
    let ticket = if i % 11 == 0 { u64::MAX } else { next(s) };
    let target = if i % 4 == 0 { "other" } else { path };
    let named = i % 5 != 0;
    let old = i % 3 != 0;
    let item = Mounted {
        node: (i % 7 != 0).then_some(i),
        test_id: named.then(|| target.into()),
    };
    let shown = k::ses_history_shown(
        item.node.is_some(),
        named,
        target.as_bytes(),
        path.as_bytes(),
    )
    .unwrap();
    assert_eq!(
        shown,
        original::shown_node(&[item], path).is_some(),
        "case {i} {raw:?}"
    );
    let mut all = [entry(0), entry(1), entry(2)];
    let mut writes = vec![];
    let mut pool = vec![];
    for (rank, r) in all.iter_mut().enumerate() {
        for pos in 0..((next(s) >> 8) % 4) {
            let name = if pos == 0 { target } else { path };
            let before = if pos == 0 { old } else { next(s) & 1 != 0 };
            writes.push(k::SesHistoryWrite {
                rank: rank as u32,
                index: pos as u32,
                first: pool.len() as u32,
                count: name.len() as u32,
                old: before.into(),
            });
            pool.extend_from_slice(name.as_bytes());
            r.writes.push(Written {
                path: name.into(),
                new: format!("{rank}.{pos}"),
                old: before.then(String::new),
                at: None,
            });
        }
    }
    let result = State {
        engine: Frame {
            named,
            ..Default::default()
        },
    }
    .slot(&all, path);
    let reader = linked_queries::Reader {
        engine: Frame {
            named,
            ..Default::default()
        },
    };
    assert_eq!(
        reader.state(&all, path),
        result,
        "linked writes {i} {raw:?}"
    );
    let mut positions = [0; 9];
    let got = k::ses_history_state(path.as_bytes(), named, &writes, &pool, &mut positions).unwrap();
    let lookup = |id: u32| {
        let w = &writes[id as usize];
        let r = &all[w.rank as usize];
        (r, &r.writes[w.index as usize])
    };
    match result {
        Ok(Why::State(answer)) => {
            let want = if answer.written.is_some() {
                1
            } else if answer.launched.is_some() {
                2
            } else {
                0
            };
            assert_eq!(got.tag, want, "case {i} {raw:?}");
            assert_eq!(
                got.payload as usize,
                answer.earlier.len() + usize::from(want != 0),
                "case {i} {raw:?}"
            );
            if want != 0 {
                let (r, w) = lookup(positions[0]);
                if let Some((by, last)) = answer.written {
                    assert_eq!((r.turn, w), (by.turn, &last), "case {i} {raw:?}");
                }
                if let Some(launch) = answer.launched {
                    assert_eq!(
                        text(13, r.turn, 0, &w.new, "", ""),
                        launch,
                        "case {i} {raw:?}"
                    );
                }
            }
            for (p, prior) in answer.earlier.iter().enumerate() {
                assert_eq!(
                    lookup(positions[p + 1]).0.turn,
                    prior.turn,
                    "case {i} {raw:?}"
                );
            }
        }
        Err(e) => {
            assert_eq!(got.tag, 3, "case {i} {raw:?}");
            assert_eq!(text(20, 0, 0, path, "", ""), e, "case {i} {raw:?}");
        }
        _ => unreachable!(),
    }
    let hit = all.iter().flat_map(|r| &r.writes).any(|w| w.path == path);
    let actual = writes.iter().any(|w| {
        k::ses_history_write(
            path.as_bytes(),
            &pool[w.first as usize..][..w.count as usize],
            w.old != 0,
            0,
        )
        .unwrap()
            != 0
    });
    assert_eq!(actual, hit, "case {i} {raw:?}");
    assert_eq!(
        k::ses_history_write(path.as_bytes(), target.as_bytes(), old, 0).unwrap(),
        if path != target {
            0
        } else if old {
            1
        } else {
            2
        },
        "case {i} {raw:?}"
    );

    let issue = |ticket, target: &str| Issued {
        ticket,
        target: target.into(),
        method: String::new(),
        url: String::new(),
    };
    if i % 9 != 0 {
        all[0].issued.push(issue(ticket, path))
    }
    let other = ticket.wrapping_add(1);
    all[1].url = target.into();
    all[2].url = path.into();
    for r in &mut all[1..] {
        let bits = next(s);
        if bits & 1 != 0 {
            r.input = Input::Deliver {
                ticket,
                reply: String::new(),
            }
        }
        if bits & 2 != 0 {
            r.cancelled.push(ticket)
        }
        if bits & 4 != 0 {
            r.issued.push(issue(other, target))
        }
        r.commit = match (bits >> 3) & 3 {
            0 => Commit::Accepted,
            1 => Commit::Refused { cause: path.into() },
            2 => Commit::ReplyRefused { cause: path.into() },
            _ => Commit::Door {
                verdict: path.into(),
            },
        };
    }
    assert_eq!(
        reader.request(&all, ticket),
        original::ask(&all, ticket).ok(),
        "linked query {i} {raw:?}"
    );
    if i < 512 {
        let mut wide = vec![entry(0); 257];
        wide.extend_from_slice(&all);
        if i == 0 {
            let long = "界".repeat(24000);
            wide[255].writes.push(Written {
                path: long.clone(),
                new: "value".into(),
                old: Some("".into()),
                at: None,
            });
            wide[255].issued.push(issue(ticket, &long));
            wide[256].issued.push(issue(other, &long));
            wide[256].cancelled.push(ticket);
            assert_eq!(
                reader.state(&wide, &long),
                State {
                    engine: reader.engine
                }
                .slot(&wide, &long)
            );
        }
        assert_eq!(
            reader.request(&wide, ticket),
            original::ask(&wide, ticket).ok(),
            "wide request {i}"
        );
        assert_eq!(
            reader.state(&wide, path),
            State {
                engine: reader.engine
            }
            .slot(&wide, path),
            "wide state {i}"
        );
    }
    let mut facts = vec![];
    pool.clear();
    for r in &all {
        let mut add = |tag, id, t: &str| {
            facts.push(k::SesHistoryFact {
                tag,
                rank: r.turn as u32,
                id,
                first: pool.len() as u32,
                count: t.len() as u32,
            });
            pool.extend_from_slice(t.as_bytes())
        };
        let kind = match r.commit {
            Commit::Accepted => 0,
            Commit::Refused { .. } => 1,
            Commit::ReplyRefused { .. } => 2,
            Commit::Door { .. } => 3,
        };
        add(0, kind, &r.url);
        for row in &r.issued {
            add(1, row.ticket, &row.target)
        }
        for t in &r.cancelled {
            add(2, *t, "")
        }
        if let Input::Deliver { ticket, .. } = r.input {
            add(3, ticket, "")
        }
    }
    let got = k::ses_history_request(ticket, &facts, &pool).unwrap();
    match original::ask(&all, ticket) {
        Ok(Why::Request(answer)) => {
            assert_eq!(got.issue, 2, "case {i} {raw:?}");
            assert_eq!(
                got.settled,
                answer.settled.as_ref().map_or(0, |v| v.by.turn as u32 + 1),
                "case {i} {raw:?}"
            );
            if let Some(settled) = answer.settled {
                let at = (got.settled - 1) as usize;
                let r = &all[at];
                let why = match got.reason {
                    1..=4 => text(20 + got.reason, got.next, 0, &all[at - 1].url, &r.url, ""),
                    5 => path.into(),
                    6 => match &r.commit {
                        Commit::Accepted => text(25, 0, 0, "", "", ""),
                        Commit::Refused { cause } => text(26, 0, 0, cause, "", ""),
                        Commit::ReplyRefused { cause } => text(27, 0, 0, cause, "", ""),
                        _ => panic!("case {i} {raw:?}"),
                    },
                    _ => panic!("case {i} {raw:?}"),
                };
                assert_eq!(settled.because, why, "case {i} {raw:?}");
                assert_eq!(
                    settled.how,
                    match got.reason {
                        5 => How::RefusedAtDoor,
                        6 => How::Completed,
                        _ => How::Cancelled,
                    },
                    "case {i} {raw:?}"
                );
            } else {
                assert_eq!(got.reason, 0, "case {i} {raw:?}")
            }
        }
        Err(e) => {
            assert_eq!(got.issue, 0, "case {i} {raw:?}");
            assert_eq!(text(18, ticket, 0, "", "", ""), e, "case {i} {raw:?}");
        }
        _ => unreachable!(),
    }
    assert_eq!(
        text(59, 0, 0, path, "", ""),
        format!("{path:?}"),
        "case {i} {raw:?}"
    );
    let mut held = vec![0, 1, ticket, other, u64::MAX];
    held.sort_unstable();
    held.dedup();
    let kept: Vec<_> = held
        .iter()
        .enumerate()
        .filter_map(|(k, t)| (i & (1 << k) != 0).then_some(*t))
        .collect();
    let released = [other, ticket, other, 0, 1, ticket];
    let ranks = [0, 1, 1, 1, 2, 3];
    let mut rows = [k::SesHistoryOrigin::default(); 5];
    let n = k::ses_history_restore(&held, &kept, &released, &ranks, 0, &[], &mut rows).unwrap();
    let mut n_expected = 0;
    for t in held.iter().filter(|t| !kept.contains(t)) {
        let origin = released
            .iter()
            .position(|x| x == t)
            .map_or(0, |k| ranks[k] + 1);
        let got = rows[n_expected];
        assert_eq!(
            (got.ticket, got.origin, got.cursor),
            (*t, origin, 0),
            "case {i} {held:?} {kept:?}"
        );
        n_expected += 1;
    }
    assert_eq!(n, n_expected as i64, "case {i} {held:?} {kept:?}");
}

fn layout_case(i: u32, s: &mut u64, raw: &[u8]) -> u32 {
    const DIMENSIONS: [&str; 12] = [
        "width", "height", "x", "left", "y", "top", "right", "bottom", "centerX", "centerY",
        "baseline", "bogus",
    ];
    const SPECIAL: [u32; 9] = [
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc12345, 0x7f7fffff, 0xff7fffff,
    ];
    let mut fields = [0.; 5];
    for (pos, x) in fields.iter_mut().enumerate() {
        *x = f32::from_bits(if i < 108 {
            SPECIAL[(i / 12) as usize]
        } else if i < 200 {
            SPECIAL[(i as usize + pos) % 9]
        } else {
            next(s) as u32
        })
    }
    let status = if i < 108 { 0 } else { (next(s) % 12) as u32 };
    let frame = Frame {
        fields,
        status,
        baseline: i < 108 || next(s) & 1 == 1,
        named: false,
    };
    let [x, y, w, h, o] = fields;
    let mut values = [0x6868u64];
    let valid = std::str::from_utf8(raw);
    let d = if i >= 108 && i % 4 == 0 {
        raw
    } else {
        DIMENSIONS[(i % 12) as usize].as_bytes()
    };
    let name = valid.unwrap_or("missing");
    // Compare the actual adapter loop with the unmodified Rust method,
    // including call order, empty batches, multiple ranks and error text.
    let dim = std::str::from_utf8(d).unwrap_or("unknown");
    let mut batch = vec![(name.to_owned(), dim.to_owned())];
    if i >= 108 && i % 31 == 0 {
        batch.clear();
    }
    if i >= 108 && i % 7 == 0 {
        batch.insert(0, ("first".into(), "height".into()));
    }
    events();
    let expected = State { engine: frame }.layout(&batch);
    let calls = events();
    let got = State { engine: frame }.linked_layout(&batch);
    assert_eq!(calls, events(), "case {i} {batch:?} {fields:?}");
    match (expected, got) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a.len(), b.len(), "case {i} {batch:?}");
            for (v, z) in a.into_iter().zip(b) {
                assert!(
                    (v.is_nan() && z.is_nan()) || v.to_bits() == z.to_bits(),
                    "case {i} {batch:?} {fields:?} {v:?} {z:?}"
                );
            }
        }
        (a, b) => assert_eq!(a, b, "case {i} {batch:?} {fields:?}"),
    }
    let Ok(dimension) = std::str::from_utf8(d) else {
        assert_eq!(
            k::ses_history_layout(&mut values, 0, d, true, false, x, y, w, h, true, o).unwrap(),
            9,
            "case {i} {raw:?}"
        );
        assert_eq!(values, [0x6868]);
        return 0;
    };
    let want = State { engine: frame }.layout(&[(name.into(), dimension.into())]);
    let mut nodes = [0u32];
    let find = k::ses_history_find(&mut nodes, 0, if status <= 2 { status } else { 0 }, 0).unwrap();
    let code = k::ses_history_layout(
        &mut values,
        0,
        d,
        status != 4,
        status == 5,
        x,
        y,
        w,
        h,
        frame.baseline,
        o,
    )
    .unwrap();
    let final_tag = if status == 3 {
        3
    } else if find.tag != 0 {
        find.tag
    } else {
        code
    };
    match want {
        Ok(r) => {
            assert_eq!(final_tag, 0, "case {i} {fields:?} {dimension:?}");
            let got = f64::from_bits(values[0]);
            if r[0].is_nan() {
                assert!(got.is_nan(), "case {i} {fields:?} {dimension:?}");
                return 1;
            }
            assert_eq!(
                values[0],
                r[0].to_bits(),
                "case {i} {fields:?} {dimension:?}"
            );
        }
        Err(e) => {
            assert!(final_tag > 0, "case {i} {fields:?} {dimension:?}");
            assert_eq!(
                text(
                    59 + final_tag,
                    0,
                    0,
                    if final_tag == 7 { dimension } else { name },
                    "",
                    ""
                ),
                e,
                "case {i} {fields:?} {raw:?}"
            );
        }
    }
    0
}

const SEED: u64 = 0xbee5_8024_e551_0a01;
fn main() {
    let mut args = std::env::args().skip(1);
    let count: u32 = args.next().unwrap().parse().unwrap();
    let focus = args.next().unwrap();
    let mut counts = std::collections::BTreeMap::new();
    let record = focus == "record" || focus == "all";
    let layout = focus == "layout" || focus == "all";
    let replies = focus == "all" || focus == "replies";
    let between = focus == "all" || focus == "between";
    let mut state = SEED;
    let mut invalid = 0u32;
    let mut nan = 0u32;
    let mut iterations = 0;
    for i in 0..count {
        let raw = sample(i, &mut state);
        if std::str::from_utf8(&raw).is_err() {
            invalid += 1;
        }
        if record {
            let name = std::str::from_utf8(&raw).unwrap_or("bad");
            assert_eq!(
                record_linked::trace(i, name),
                record_stock::trace(i, name),
                "record trace {i} {raw:?}"
            );
            record_case(i, &mut state, &raw);
        }
        if layout {
            nan += layout_case(i, &mut state, &raw);
        }
        if replies {
            let mut seed = state;
            let stock = replies_stock::trace(i, &mut seed);
            let linked = replies_linked::trace(i, &mut state);
            assert_eq!(linked, stock, "reply trace {i}");
        }
        if between {
            between_case(i, &mut state, &raw);
        }
        iterations += 1;
    }
    if record {
        for name in [
            "ses_why",
            "ses_history_state",
            "ses_history_write",
            "ses_history_shown",
            "ses_history_request",
            "ses_history_message",
            "display_f64",
            "record_traces",
            "query_traces",
            "ses_history_restore",
        ] {
            counts.insert(name, iterations);
        }
    }
    if layout {
        counts.insert("ses_history_layout", iterations);
        counts.insert("layout_traces", iterations);
    }
    if replies {
        counts.insert("reply_traces", iterations);
    }
    if between {
        counts.insert("between_traces", iterations);
    }
    println!(
        "{}",
        serde_json::json!({"seed":SEED,"counts":counts,"invalid_utf8":invalid,"nan_class":nan})
    );
}
use exact_session::api;
#[path = "../src/state/between.rs"]
mod between;
mod linked_between;
fn between_case(i: u32, s: &mut u64, raw: &[u8]) {
    use api::Op;
    use exact_engine_api::{Arrival, Question, DEFAULT_VIEWPORT};
    let name = std::str::from_utf8(raw).unwrap_or("unknown");
    let edit = (i & 1 != 0).then(|| name.to_owned());
    let place = || exact_session_host::selection::Place {
        file: name.into(),
        start: i,
        end: i,
    };
    let arg = || api::EditPlace {
        file: name.into(),
        start: 0,
        end: name.len(),
        was: name.into(),
    };
    let origin = (i / 2) % 3;
    let special = [
        0,
        0x8000000000000000,
        1,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8aaaabbbbcccc,
    ];
    let bits = if i < 100 {
        special[(i as usize / 2) % 6]
    } else {
        next(s)
    };
    let arrival = Arrival::try_from(f64::from_bits(bits)).ok();
    let op = if i & 4 != 0 {
        Op::Sync(Question::SetToken {
            name: name.into(),
            value: name.into(),
        })
    } else {
        Op::TakeRevision
    };
    macro_rules! make {
        ($module:ident) => {{
            use $module::{Between, SourceEdit};
            match (i / 6) % 3 {
                0 => Between::Call {
                    op: op.clone(),
                    edit: edit.clone(),
                    source: match origin {
                        0 => None,
                        1 => Some(SourceEdit::Declaration(place())),
                        _ => Some(SourceEdit::Argument(arg(), name.into())),
                    },
                },
                1 => Between::Resize(Op::Resize(DEFAULT_VIEWPORT), arrival),
                _ => Between::ResetPresentation,
            }
        }};
    }
    let stock = make!(between);
    let linked = make!(linked_between);
    let mut table = [k::SesBetween::default(); 3];
    let rank = (i % 3) as usize;
    linked.capture(i as usize, rank as u32, &mut table);
    let row = &table[rank];
    assert_eq!(linked.call(), stock.call(), "{i} {raw:?}");
    assert_eq!(linked.edit(), stock.edit(), "{i} {raw:?}");
    let place = match &stock {
        between::Between::Call {
            source: Some(between::SourceEdit::Argument(..)),
            ..
        } => 2,
        between::Between::Call {
            source: Some(_), ..
        } => 1,
        _ => 0,
    };
    let stamp = matches!(&stock, between::Between::Resize(_, Some(_)));
    let slot = rank as u32 + 1;
    let op = match stock.call() {
        Some(Op::Sync(Question::SetToken { .. })) => 2,
        Some(_) => 4,
        None => 0,
    };
    assert_eq!(
        (row.turn, row.payload, row.source, row.edit, row.arrival),
        (
            i as u64,
            op,
            place,
            u32::from(stock.edit().is_some()) * slot,
            u32::from(stamp) * slot
        ),
        "{i} {raw:?}"
    );
}
