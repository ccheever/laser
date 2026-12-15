// Fixed-seed, structurally valid cases mixed with targeted damage.
use exact_game_core::{
    data::{Hasher, Writer},
    CHANCE_ID,
};
use exact_game_durable::{Refusal, Store};
use std::cell::RefCell;

fn hash(b: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(b);
    h.finish()
}
fn shape(w: &mut Writer, x: u32, tag: u8) {
    for i in 0..(if x % 37 == 0 { x % 67 } else { x % 5 }) {
        w.u8(if i % 2 == 0 { 12 } else { 14 });
    }
    w.u8(if x % 5 == 0 { tag } else { (x % 11) as u8 });
}
fn tail(w: &mut Writer, x: u32, tag: u8) {
    w.bytes(&x.to_le_bytes());
    w.bytes(b"");
    w.bytes(b"\0\n");
    w.u64(x.into());
    w.len(2);
    w.str("a");
    w.bytes(b"");
    match x % 8 {
        0 => w.bytes(&[tag]),
        1 => w.str("a"),
        2 => w.str(""),
        3 => w.str("ß\0"),
        _ => w.str("b"),
    }
    w.bytes(b"payload");
}
fn save(x: u32, tag: u8) -> Vec<u8> {
    let mut w = Writer::new();
    w.raw(b"EXACT3GS");
    w.u32(if x % 17 == 0 { tag.into() } else { 3 + x % 3 });
    w.u64(x.into());
    w.u64(21);
    w.u32(60);
    w.u64(if x % 29 == 0 { x.into() } else { CHANCE_ID });
    shape(&mut w, x, tag);
    w.len(1);
    w.u64(7);
    w.u8(match x % 11 {
        0 => tag,
        1 => 2,
        _ => 0,
    });
    w.u8(3);
    w.len(2);
    for id in [5, if x % 4 == 0 { x as u64 % 7 } else { 9 }] {
        w.u64(id);
        if x % 3 == 0 {
            w.u8(1);
            w.u64(11)
        } else {
            w.u8(if x % 19 == 0 { tag } else { 0 });
            w.u8(3)
        }
    }
    w.u64(x.into());
    w.u64(73);
    w.bytes(b"args");
    if x % 3 == 0 {
        w.bytes(b"supplied")
    }
    w.bytes(b"alloc");
    w.bytes(&[tag; 128][..(x % 129) as usize]);
    w.bytes(if x % 13 == 0 { b"bad" } else { b"" });
    w.bytes(b"");
    tail(&mut w, x, tag);
    let mut b = w.into_bytes();
    let at = (x as usize / 13) % b.len();
    match x % 9 {
        0 => b.truncate(at),
        1 => b[at] ^= tag,
        2 => b.push(tag),
        3 => b[41..45].copy_from_slice(&u32::MAX.to_le_bytes()),
        _ => (),
    }
    b
}
#[derive(Debug)]
struct Pair {
    root: Vec<u8>,
    delta: Vec<u8>,
    x: u32,
    log: RefCell<Vec<String>>,
}
impl Store for Pair {
    fn names(&self) -> Result<Vec<String>, Refusal> {
        Ok(vec![format!("x-d-{:016x}", self.x)])
    }
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Refusal> {
        self.log.borrow_mut().push(key.to_string());
        match key {
            "x-r-a" => Ok(Some(self.root.clone())),
            "x-r-b" if self.x % 101 == 0 => Err(Refusal::Fault),
            "x-d-0000000000000001" if self.x % 13 == 0 => Err(Refusal::Unavailable),
            "x-d-0000000000000001" => Ok(Some(self.delta.clone())),
            _ => Ok(None),
        }
    }
    fn put(&mut self, _: &str, _: &[u8]) -> Result<(), Refusal> {
        unreachable!()
    }
    fn drop(&mut self, _: &str) -> Result<(), Refusal> {
        unreachable!()
    }
}
fn pair(x: u32, tag: u8) -> Pair {
    let mut raw = Writer::new();
    raw.u32(if x % 7 == 0 { x } else { 1 });
    raw.u32(if x % 5 == 0 { u32::MAX } else { 0 });
    raw.u32(1);
    raw.u32(x);
    let mut d = Writer::new();
    d.raw(b"E3DL");
    d.u32(1);
    d.u64(1);
    d.u8(if x % 9 == 0 { tag } else { 0 });
    d.bytes(raw.as_bytes());
    let mut delta = d.into_bytes();
    if x % 17 == 0 {
        delta.truncate(x as usize % delta.len())
    }
    let mut w = Writer::new();
    w.u64(x.into());
    w.u64(1);
    w.u64(11);
    w.u64(22);
    w.u32(60);
    w.u64(CHANCE_ID);
    shape(&mut w, x, tag);
    w.u64(0);
    w.u64(73);
    w.u32(match x % 8 {
        0 => tag.into(),
        1 => 512,
        _ => 64,
    });
    w.u32(1);
    w.u64(42);
    w.len(1);
    w.u32(0);
    w.u32(1);
    w.u64(1);
    w.u32(if x % 31 == 0 { x } else { 16 });
    w.u32(if x % 23 == 0 { tag.into() } else { 21 });
    w.u64(hash(raw.as_bytes()) ^ u64::from(x % 11 == 0));
    w.len(0);
    w.len(1);
    w.u64(17);
    w.u8(3);
    w.len(0);
    w.len(1);
    w.u64(18);
    w.u8(if x % 10 == 0 { tag } else { 1 });
    w.u8(3);
    w.bytes(b"");
    w.u8(if x % 19 == 0 { tag } else { 0 });
    tail(&mut w, x, tag);
    let mut b = w.into_bytes();
    let at = x as usize / 7 % b.len();
    match x % 14 {
        0 => b.truncate(at),
        1 => b[at] ^= tag,
        _ => (),
    }
    let mut h = Writer::new();
    h.raw(b"E3RT");
    h.u32(1);
    h.u64(hash(&b) ^ u64::from(x % 37 == 0));
    h.raw(&b);
    Pair {
        root: h.into_bytes(),
        delta,
        x,
        log: RefCell::default(),
    }
}
fn main() {
    let mut seed = 0xf135716du32;
    let mut accepted = [0usize; 4];
    let mut cases = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed;
        let tag = (i / 257) as u8;
        let src = save(x, tag);
        let want = exact_game_core::compact_save(&src);
        let got = backend::compact_save(&src);
        assert_eq!(
            format!("{:?}", want.as_ref().err()),
            format!("{:?}", got.as_ref().err()),
            "case {i} {src:?}"
        );
        assert_eq!(want.as_ref().ok(), got.as_ref().ok(), "case {i} {src:?}");
        if let (Err(a), Err(b)) = (&want, &got) {
            assert_eq!(a.to_string(), b.to_string(), "case {i} {src:?}")
        }
        accepted[0] += usize::from(want.is_ok());
        let s = pair(x, tag);
        macro_rules! compare {
            ($index:expr,$a:expr,$b:expr) => {{
                let want = $a;
                let log = s.log.take();
                let got = $b;
                assert_eq!(log, s.log.take(), "case {i} {s:?}");
                assert_eq!(format!("{want:?}"), format!("{got:?}"), "case {i} {s:?}");
                if let (Err(a), Err(b)) = (&want, &got) {
                    assert_eq!(a.to_string(), b.to_string(), "case {i} {s:?}")
                }
                accepted[$index] += usize::from(want.is_ok());
            }};
        }
        compare!(
            1,
            exact_game_core::assemble_autosave(&s, "x"),
            backend::assemble_autosave(&s, "x")
        );
        compare!(
            2,
            exact_game_core::AutosaveTracker::open("x", &s)
                .map(|t| (t.is_uncertain(), t.reclaim_owed())),
            backend::AutosaveTracker::open("x", &s).map(|t| (t.is_uncertain(), t.reclaim_owed()))
        );
        let mut prefix = "x".repeat(x as usize % 36);
        if x % 2 == 1 {
            prefix.push(char::from(tag))
        }
        compare!(
            3,
            exact_game_core::AutosaveTracker::new(&prefix).map(|_| ()),
            backend::AutosaveTracker::new(&prefix).map(|_| ())
        );
        cases += 1;
    }
    for (name, n) in ["compact_save", "assemble_autosave", "open", "new"]
        .iter()
        .zip(accepted)
    {
        assert!(n > 0 && n < cases);
        println!("{name} {cases} {n}");
    }
}
