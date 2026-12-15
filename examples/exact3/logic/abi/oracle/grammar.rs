// One stream per public decoder. Build raw messages without consulting
// either ABI encoder so even unreachable encodings enter the comparison.
use super::{port, reference};
use exact_data_seam::{
    exact_canvas::Context2d, Answer, DataError, DataSource, DrawReply, DrawRequest, Drawn, Outcome,
    Overlaid, Store, Target, Write,
};
use exact_plan::{bytes::Writer, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::collections::{hash_map::DefaultHasher, HashSet};
use std::hash::Hasher;

const SEED: u64 = 0x7d34_1b29_18cd_5093;
const CASES: u32 = 1_000_000;
const DECODERS: [&str; 7] = [
    "metadata_reply",
    "unit_reply",
    "call_reply",
    "overlay_reply",
    "read_draw_reply",
    "Session::dispatch",
    "Session::draw",
];

// SplitMix64. A case has its own stream, independent of all earlier lengths.
struct Gen(u64);
impl Gen {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[(self.next() % u64::try_from(choices.len()).unwrap()) as usize]
    }
    fn bit(&mut self) -> u8 {
        self.next().to_le_bytes()[0] & 1
    }
    fn tag(&mut self, tags: &[u8]) -> u8 {
        if self.next() % 16 == 0 {
            self.next().to_le_bytes()[0]
        } else {
            self.pick(tags)
        }
    }
    fn text(&mut self, w: &mut Writer) {
        match self.next() % 32 {
            0 => {
                w.u32(1);
                w.u8(0xff);
            }
            1 => {
                w.u32(3);
                w.bytes(&[0xed, 0xa0, 0x80]);
            }
            2 => w.string(&"λ".repeat(self.pick(&[255, 256, 257]))),
            3 => w.string(""),
            4 => w.string("a\0\n\r\u{1f}δ"),
            5 => w.string("π\n🙂"),
            _ => w.string(&format!("{:016x}", self.next())),
        }
    }
    fn bits(&mut self) -> u64 {
        let any = self.next();
        self.pick(&[
            any,
            0,
            1,
            1 << 63,
            0x7ff0000000000000,
            0xfff0000000000000,
            0x7ff8000000000034,
            0x7ff0000000000001,
            0x3ff0000000000000,
        ])
    }
    fn value(&mut self, w: &mut Writer) {
        let depth = if self.next() % 40 == 0 {
            self.pick(&[62, 63, 64, 65])
        } else {
            self.next() % 4
        };
        for _ in 0..depth {
            let outer = self.pick(&[5, 6, 7]);
            w.u8(outer);
            if outer != 5 {
                w.u32(1);
            }
        }
        let leaf = self.tag(&[0, 1, 2, 3, 4, 6, 7]);
        w.u8(leaf);
        match leaf {
            0 => w.u64(self.bits()),
            1 => w.u8(self.tag(&[0, 1])),
            2 => self.text(w),
            6 | 7 => {
                let count = self.pick(&[0, 1, 2, 3]);
                w.u32(count);
                for _ in 0..count {
                    w.u8(2);
                    self.text(w);
                }
            }
            _ => {}
        }
    }
    fn args(&mut self, w: &mut Writer) {
        w.u8(6);
        let n = self.pick(&[0, 1, 1, 2]);
        w.u32(n);
        for _ in 0..n {
            self.value(w);
        }
    }
    fn scope(&mut self, w: &mut Writer) {
        w.u8(self.tag(&[0, 1]));
        self.text(w);
    }
    fn http(&mut self, w: &mut Writer, tag: u8) {
        if tag != 1 {
            w.u32(self.pick(&[0, 1, 2, 65536, 67108863, 67108864, 67108865, u32::MAX]));
        }
        self.scope(w);
        w.string(self.pick(&["GET", "POST", "get", ""]));
        w.string(self.pick(&[
            "https://a",
            "ws://x",
            "exact-process:",
            "exact-process:x",
            "exact-auth:",
            "exact-native:",
            "wss://x",
            "",
        ]));
        let headers = self.bit();
        w.u32(headers.into());
        if headers != 0 {
            self.text(w);
            self.text(w);
        }
        if self.bit() == 0 {
            w.u32(0)
        } else {
            self.text(w);
        }
        if tag >= 9 {
            let n = self.pick(&[0, 0, 1, 2, 3]);
            w.u32(n);
            for _ in 0..n {
                w.string(self.pick(&["chat", "a", "a", "", "b c", "☃", "\t"]));
            }
        }
        if tag == 10 {
            self.text(w);
            w.string(self.pick(&["x", "x.y", "a..b", ".t", ""]));
            w.u8(self.tag(&[0, 1]));
        }
    }
    fn result(&mut self, w: &mut Writer, tag: u8) {
        w.u8(tag);
        match tag {
            0 => self.value(w),
            2..=4 => self.text(w),
            1 | 6 | 9..=11 => self.http(w, tag),
            5 | 7 | 8 | 16 | 17 => {
                self.text(w);
                if matches!(tag, 8 | 16 | 17) {
                    self.text(w);
                }
                if tag == 17 {
                    w.string("image/png");
                    w.u8(self.tag(&[0, 1]));
                    w.u64(self.bits());
                }
                self.scope(w);
            }
            12..=15 => {
                if tag == 15 && self.bit() == 1 {
                    w.u8(14);
                }
                let preload = tag == 13 || (tag > 13 && self.bit() == 1);
                if tag > 13 && preload {
                    w.u8(13);
                }
                if preload {
                    w.string(self.pick(&["a", "", "A", "z-8"]));
                }
                if tag == 12 || self.bit() == 1 {
                    if tag != 12 {
                        w.u8(12);
                    }
                    w.string(self.pick(&[
                        "default",
                        "no-store",
                        "only-if-cached",
                        "no-cache",
                        "bad",
                        "",
                    ]));
                }
                let inner = self.tag(&[1, 1, 1, 6, 9, 10, 11, 14, 15]);
                w.u8(inner);
                if matches!(inner, 1 | 6 | 9..=11) {
                    self.http(w, inner);
                }
            }
            _ => {}
        }
    }
    fn call(&mut self, w: &mut Writer, i: u32) {
        w.u8(self.bit());
        // Keep the entropy draw count bounded. Corrupt only the result
        // suffix, never a count which the host replays in a loop.
        w.u32(1);
        w.string(&format!("topic-{}", self.next()));
        w.u32(self.bit().into());
        let writes = self.bit();
        w.u32(writes.into());
        if writes != 0 {
            w.string(self.pick(&["a", "a", "a", "exact.kept.a", "unknown"]));
            let kind = self.tag(&[0, 1, 2, 3]);
            w.u8(kind);
            if kind & 1 != 0 {
                self.text(w);
            }
        }
        let ops = self.pick(&[0, 0, 0, 1]);
        w.u32(ops);
        if ops != 0 {
            w.u32(7);
            let kind = self.tag(&[0, 1, 2]);
            w.u8(kind);
            if kind == 2 {
                w.u16(1000);
            }
            self.text(w);
        }
        w.u8(self.tag(&[0, 1]));
        w.string("overload");
        let tag = if i < 512 {
            i.to_le_bytes()[0]
        } else {
            self.tag(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17])
        };
        self.result(w, tag);
    }
    fn outcome(&mut self, w: &mut Writer) {
        let tag = self.tag(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        w.u8(tag);
        match tag {
            0 => {
                w.u16(204);
                w.u32(0);
                self.text(w);
            }
            7 => {}
            8 | 12 => {
                self.text(w);
                self.text(w);
                self.text(w);
                w.u32(7);
                self.text(w);
            }
            11 => {
                w.u16(1001);
                self.text(w);
                w.u8(self.tag(&[0, 1]));
            }
            _ => self.text(w),
        }
    }
    fn dispatch(&mut self, w: &mut Writer) {
        let op = self.tag(&[0, 1, 2, 3, 3, 4, 4, 4, 5, 5]);
        w.u8(op);
        match op {
            1 => self.text(w),
            3 | 4 => {
                self.text(w);
                self.args(w);
                let target = self.tag(&[0, 1, 2, 3]);
                w.u8(target);
                if target != 0 {
                    w.u32(self.pick(&[0, 42, u32::MAX]));
                }
                if target == 3 {
                    w.u64(self.next());
                }
                w.u32(1);
                w.string("a");
                w.u32(1);
                w.string("a");
                self.text(w);
                if op == 4 {
                    self.outcome(w);
                }
                let turn = self.tag(&[0, 1, 2]);
                w.u8(turn);
                if turn == 2 {
                    w.u32(7);
                    w.u64(8);
                }
                w.u32(1);
                w.u32(7);
                w.u64(8);
                w.u64(self.next());
            }
            5 => {
                self.text(w);
                self.args(w);
                self.value(w);
                w.u32(1);
                w.u64(self.next());
                self.text(w);
                self.text(w);
                self.args(w);
                let reply = self.tag(&[0, 1]);
                w.u8(reply);
                if reply == 1 {
                    self.value(w);
                }
                w.u8(self.tag(&[0, 1, 2, 255]));
            }
            _ => {}
        }
    }
    fn draw(&mut self, w: &mut Writer) {
        let kind = self.tag(&[0, 0, 0, 1]);
        w.u8(kind);
        w.u64(self.next() % 8);
        if kind == 1 {
            return;
        }
        w.u32(self.bit().into());
        w.u64(self.next());
        self.text(w);
        self.args(w);
        w.u32(1);
        self.text(w);
        w.u64(self.bits());
        w.u64(self.bits());
        w.u8(self.tag(&[0, 1, 2]));
        w.u64(self.bits());
        w.u64(self.bits());
        w.u32(12);
        w.u32(23);
        w.u64(self.bits());
        let color = self.tag(&[0, 1]);
        w.u8(color);
        if color != 0 {
            w.bytes(&[1, 11, 254]);
            w.u64(self.bits());
        }
        w.u8(self.tag(&[0, 1, 2, 3]));
    }
    fn message(&mut self, mode: usize, i: u32) -> Vec<u8> {
        let mut w = Writer::default();
        w.u32(reference::ABI);
        if mode != 5 {
            w.u8([0, 1, 2, 3, 5, 0, 5][mode]);
        }
        match mode {
            0 => {
                self.text(&mut w);
                self.text(&mut w);
            }
            1 => {
                if i % 6 == 0 {
                    w.u8(0);
                    w.u8(3);
                } else {
                    let tag =
                        self.tag(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]);
                    self.result(&mut w, tag);
                }
            }
            2 => self.call(&mut w, i),
            3 => {
                let tag = self.tag(&[0, 1, 1, 2, 3]);
                w.u8(tag);
                match tag {
                    1 => {
                        self.value(&mut w);
                        w.u32(2);
                        w.u64(self.next());
                        w.u64(self.next());
                    }
                    2 | 3 => self.text(&mut w),
                    _ => {}
                }
            }
            4 => {
                let count = self.pick(&[0, 1, 2, 4]);
                w.u32(count);
                for _ in 0..count {
                    self.text(&mut w);
                }
                w.u8(self.tag(&[0, 1]));
                let error = self.tag(&[0, 1]);
                w.u8(error);
                if error != 0 {
                    self.text(&mut w);
                }
            }
            5 => self.dispatch(&mut w),
            6 => self.draw(&mut w),
            _ => unreachable!(),
        }
        let mut b = w.into_vec();
        let byte = i.to_le_bytes()[0];
        if i < 256 {
            b[4] = byte;
        } else if i < 512 {
            if mode != 2 && b.len() > 5 {
                b[5] = byte;
            }
        } else {
            let n = b.len();
            match self.next() % 16 {
                0 => b.truncate((self.next() as usize) % n),
                1 => b.extend_from_slice(&self.next().to_le_bytes()),
                2 => b[..4].copy_from_slice(&self.pick(&[0u32, 11, 13, u32::MAX]).to_le_bytes()),
                3 | 4 if mode != 2 => {
                    let at = 5 + (self.next() as usize) % (n - 4);
                    if at < n {
                        b[at] ^= self.next().to_le_bytes()[0];
                    }
                }
                5 if mode != 2 && n >= 10 => b[6..10].copy_from_slice(&u32::MAX.to_le_bytes()),
                _ => {}
            }
        }
        b
    }
}

// Make the callback arguments observable in the published bytes. Debug
// representations preserve signed zeros and treat NaNs as a single class.
// Counts grants() calls: Rust asks for them only after a call's names
// decode, so each side's count is part of the compared result.
struct Source(Rc<Cell<u64>>);
impl DataSource for Source {
    fn grants(&self) -> &str {
        self.0.set(self.0.get() + 1);
        "secret.keep a"
    }
    fn query(&mut self, source: &str, args: &[Value]) -> Result<Value, DataError> {
        Ok(Value::str(&format!("{source} {args:?}")))
    }
    fn answer_for(
        &mut self,
        target: Target,
        store: &mut Store,
        source: &str,
        args: &[Value],
    ) -> Result<Answer, DataError> {
        Ok(Answer::Now(Value::str(&format!(
            "{target:?} {source} {args:?} {:?} {:?}",
            store.snapshot(),
            store.socket_buffered()
        ))))
    }
    fn parse(
        &mut self,
        store: &mut Store,
        source: &str,
        args: &[Value],
        outcome: Outcome,
    ) -> Result<Answer, DataError> {
        Ok(Answer::Now(Value::str(&format!(
            "{source} {args:?} {outcome:?} {:?}",
            store.snapshot()
        ))))
    }
    fn parse_for(
        &mut self,
        target: Target,
        store: &mut Store,
        source: &str,
        args: &[Value],
        outcome: Outcome,
    ) -> Result<Answer, DataError> {
        self.parse(store, &format!("{source}-{target:?}"), args, outcome)
    }
    fn overlay(
        &mut self,
        source: &str,
        args: &[Value],
        answer: &Value,
        writes: &[Write<'_>],
    ) -> Result<Option<Overlaid>, DataError> {
        Ok(Some(Overlaid {
            value: Value::str(&format!("{source} {args:?} {answer:?} {writes:?}")),
            keep: writes.iter().map(|w| w.id).collect(),
        }))
    }
    fn draw(&mut self, request: &DrawRequest<'_>, _: &Context2d) -> Drawn {
        Drawn::Now(DrawReply {
            lists: vec![if request.surface.len() > 4096 {
                request.surface.len().to_le_bytes().to_vec()
            } else {
                format!("{request:?}").into_bytes()
            }],
            ..Default::default()
        })
    }
}

fn call(data: &[u8]) -> bool {
    let store = || Store::new("secret.keep a", []);
    let (mut a, mut b) = (store(), store());
    let expected = reference::call_reply(data, &mut a);
    let actual = port::call_reply(data, &mut b);
    assert_eq!(expected, actual);
    if let (Ok(Answer::Now(x)), Ok(Answer::Now(y))) = (&expected, &actual) {
        assert_eq!(x.to_bytes(), y.to_bytes());
    }
    assert_eq!(a.reads(), b.reads());
    assert_eq!(a.entropy_draws(), b.entropy_draws());
    assert_eq!(a.take_topics(), b.take_topics());
    assert_eq!(a.take_writes(), b.take_writes());
    assert_eq!(a.take_sockets(), b.take_sockets());
    assert_eq!(a.socket_overload(), b.socket_overload());
    assert_eq!(a.snapshot(), b.snapshot());
    expected.is_ok()
}

// A complete message at the public size limit, then the same grammar with
// one extra byte. The variable field is allowed to occupy all free bytes.
fn boundary(mode: usize, extra: usize) -> Vec<u8> {
    let mut prefix = Writer::default();
    let mut suffix = Writer::default();
    prefix.u32(reference::ABI);
    prefix.u8([0, 1, 2, 3, 5, 3, 5][mode]);
    match mode {
        0 => suffix.string(""),
        1 | 3 => prefix.u8(2),
        2 => {
            prefix.bytes(&[0; 22]);
            prefix.u8(5);
            suffix.u8(0);
            suffix.string("");
        }
        4 => {
            prefix.u32(1);
            suffix.bytes(&[0, 0]);
        }
        5 => {
            prefix.string("source");
            prefix.u8(6);
            prefix.u32(0);
            prefix.u8(0);
            prefix.u32(1);
            prefix.string("a");
            prefix.u32(1);
            prefix.string("a");
            suffix.u8(0);
            suffix.u32(0);
        }
        6 => {
            prefix.u8(0);
            prefix.u64(7);
            prefix.u32(1);
            prefix.u64(101);
            suffix.u8(6);
            suffix.u32(0);
            suffix.u32(0);
            suffix.bytes(&[0; 51]); // frame, color flag and direction
        }
        _ => unreachable!(),
    }
    let tail = suffix.into_vec();
    let size = reference::MAX_MESSAGE + extra;
    prefix.u32(u32::try_from(size - prefix.len() - 4 - tail.len()).unwrap());
    let mut bytes = prefix.into_vec();
    bytes.resize(size - tail.len(), b'x');
    bytes.extend_from_slice(&tail);
    bytes
}

thread_local! {
    static CURRENT: RefCell<(usize,u32,Vec<u8>)> = const { RefCell::new((0,0,Vec::new())) };
}
pub fn run() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        CURRENT.with(|state| {
            let (mode, i, b) = &*state.borrow();
            eprintln!(
                "first differing input {} seed={SEED:#x} case={i} bytes={}",
                DECODERS[*mode],
                b.iter().map(|x| format!("{x:02x}")).collect::<String>()
            );
        });
    }));
    for (mode, name) in DECODERS.iter().enumerate() {
        let (grants_a, grants_b) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let (mut a, mut b) = (
            reference::Session::new(Source(grants_a.clone())),
            port::Session::new(Source(grants_b.clone())),
        );
        let (mut rs, mut ks) = (
            reference::draw::Recorders::default(),
            port::draw::Recorders::default(),
        );
        let (mut ok, mut err) = (0_u32, 0_u32);
        let mut distinct = HashSet::with_capacity(CASES as usize);
        for i in 0..u32::MAX {
            if ok + err == CASES {
                break;
            }
            let mut rng = Gen(SEED ^ ((mode as u64) << 32) ^ u64::from(i));
            let wire = match i {
                512 | 513 => boundary(mode, usize::from(i == 513)),
                _ => rng.message(mode, i),
            };
            // Equal wires never count twice. A hash collision only costs
            // another generator iteration, without retaining whole messages.
            let mut hash = DefaultHasher::new();
            hash.write(&wire);
            if !distinct.insert(hash.finish()) {
                continue;
            }
            CURRENT.with(|state| {
                let mut s = state.borrow_mut();
                s.0 = mode;
                s.1 = i;
                s.2.clone_from(&wire);
            });
            if i == 512 || i == 513 {
                // Release the large panic-hook buffer after the pair.
                assert_eq!(wire.len(), reference::MAX_MESSAGE + usize::from(i == 513));
            }
            macro_rules! compare {
                ($rust:expr,$k:expr) => {{
                    let expected = $rust;
                    let actual = $k;
                    assert_eq!(expected, actual);
                    expected.is_ok()
                }};
            }
            let success = match mode {
                0 => compare!(
                    reference::metadata_reply(&wire),
                    port::metadata_reply(&wire)
                ),
                1 => compare!(reference::unit_reply(&wire), port::unit_reply(&wire)),
                2 => call(&wire),
                3 => {
                    let r = reference::overlay_reply(&wire);
                    let k = port::overlay_reply(&wire);
                    assert_eq!(r, k);
                    if let (Ok(Some(x)), Ok(Some(y))) = (&r, &k) {
                        assert_eq!(x.value.to_bytes(), y.value.to_bytes());
                    }
                    r.is_ok()
                }
                4 => compare!(
                    reference::draw::read_draw_reply(&wire),
                    port::draw::read_draw_reply(&wire)
                ),
                5 => compare!(a.dispatch(&wire), b.dispatch(&wire)),
                6 => {
                    // Bound the live canvas set even after byte mutations.
                    if i % 256 == 0 {
                        rs = reference::draw::Recorders::default();
                        ks = port::draw::Recorders::default();
                    }
                    compare!(a.draw(&mut rs, &wire), b.draw(&mut ks, &wire))
                }
                _ => unreachable!(),
            };
            if mode >= 5 {
                assert_eq!(a.output(), b.output());
                assert_eq!(grants_a.get(), grants_b.get(), "grants() observations");
            }
            if i == 513 {
                assert!(!success);
                CURRENT.with(|state| state.borrow_mut().2 = Vec::new());
            }
            if success {
                ok += 1;
            } else {
                err += 1;
            }
        }
        assert!(ok > 0 && err > 0 && ok + err == CASES);
        println!("grammar {name} {SEED:#x} {ok} {err}");
    }
}
