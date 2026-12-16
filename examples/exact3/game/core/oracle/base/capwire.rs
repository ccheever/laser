#![allow(dead_code, unused_imports)]
include!("tally.rs");
include!("double.rs");
mod counters {
    include!("counter.rs");
    pub fn exercise() {
        super::exercise(&mut Counter("a", 1));
        super::exercise(&mut Counter("b", 2));
    }
}
mod boundary {
    include!("stateless.rs");
    pub fn exercise() {
        super::exercise(&mut Dropper);
        super::exercise(&mut Probe::default());
    }
}

fn exercise(cap: &mut dyn Capability) {
    use data::{DecodeError, Reader, Writer};
    let src = [0xff, 2, 0x40, 0x80, 5, 0x60, 0x70, 0x90, 0x19];
    for n in 0..=src.len() {
        cap.load(&mut Reader::new(&(u64::MAX - n as u64).to_le_bytes())).unwrap();
        let mut reader = Reader::new(&src[..n]);
        let result = cap.load(&mut reader).and_then(|_| reader.finish());
        let (code, at) = match result {
            Ok(()) => (0, 0),
            Err(DecodeError::End { at }) => (1, at),
            Err(DecodeError::Invalid { at, what: "the end of the value" }) => (2, at),
            other => panic!("{other:?}"),
        };
        let mut writer = Writer::new();
        cap.save(&mut writer);
        let b = writer.as_bytes();
        let mut padded = [0; 8];
        padded[..b.len()].copy_from_slice(b);
        println!("{code}\n{}\n{at}\n{}\n{}", reader.position(), b.len(), u64::from_le_bytes(padded));
    }
}
fn main() {
    counters::exercise();
    boundary::exercise();
    exercise(&mut Double::default());
    exercise(&mut brittle::Tally::default());
}
