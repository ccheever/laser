use exact_operation::form::{Builder, Form, Instruction::*};
use exact_operation::{
    probe_affordances_with_nonce, Affordance, Candidate, Evaluation, Held, ProbeEntry, Reads, Value,
};
use std::cell::Cell;
include!("range.rs");

#[test]
fn pool_capacity() {
    assert_eq!(checked_end(u32::MAX as usize - 1, 1), u32::MAX);
    assert!(std::panic::catch_unwind(|| checked_end(u32::MAX as usize, 1)).is_err());
    assert!(std::panic::catch_unwind(|| checked_end(usize::MAX, 1)).is_err());
}

struct Errors(Cell<u32>);
impl<'a> Reads<'a> for Errors {
    type Row = ();
    type Error = u32;
    fn key(&self, _: u16, _: &[Value<'a>]) -> Result<Held<Option<()>>, u32> {
        self.0.set(self.0.get() + 1);
        Err(71)
    }
    fn field(&self, _: (), _: u32) -> Option<Value<'a>> {
        unreachable!()
    }
}

#[test]
fn probe_id_and_prefix() {
    let bytes = Builder::new(&[], 0).finish().unwrap();
    let form = Form::decode(&bytes).unwrap();
    let mut b = Builder::new(&[], 1);
    b.push(Int(4)).unwrap();
    b.push(Key {
        collection: 0,
        arity: 1,
        slot: 0,
        absent: 0,
    })
    .unwrap();
    let packet = b.finish().unwrap();
    let bad = Form::decode(&packet).unwrap();
    let catalog = [
        Candidate {
            id: u32::MAX,
            form: &form,
            arguments: &[],
        },
        Candidate {
            id: 32,
            form: &bad,
            arguments: &[],
        },
    ];
    let store = Errors(Cell::new(0));
    let mut ev = Evaluation::new();
    let unused = ProbeEntry {
        id: 10,
        affordance: Affordance::Fault,
    };
    let mut out = [unused; 2];
    for capacity in 0..=2 {
        out.fill(unused);
        let got = probe_affordances_with_nonce(
            &catalog,
            &store,
            None,
            Some(91),
            &mut ev,
            &mut out[..capacity],
        );
        assert_eq!(got, if capacity == 2 { Err(71) } else { Ok(capacity) });
        assert_eq!(store.0.get(), u32::from(capacity == 2));
        assert_eq!(out[1], unused);
        if capacity != 0 {
            assert_eq!(out[0].id, u32::MAX);
            assert!(matches!(
                out[0].affordance,
                Affordance::Ready { changes: false, .. }
            ));
        } else {
            assert_eq!(out[0], unused);
        }
    }
    assert!(ev.verdict().is_none());
    assert_eq!(ev.reads().count(), 0);
}

#[test]
fn hex_encode() {
    let bytes = exact_operation::CommitReceipt([0xab; 32]).to_hex();
    assert_eq!(&bytes, b"abababababababababababababababababababababababababababababababab");
}

#[test]
fn hex_decode() {
    let value = exact_operation::CommitReceipt::from_hex(
        "ABabABabABabABabABabABabABabABabABabABabABabABabABabABabABabABab",
    );
    assert_eq!(value, Some(exact_operation::CommitReceipt([0xab; 32])));
}
