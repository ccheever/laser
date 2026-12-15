include!(concat!(env!("S"), "/origin.rs"));
use super::{emit, spec, wire, words};
struct OriginInterim<'a>(RawOrigin<'a>);
fn names(a: &str, n: &str) -> Vec<u8> {
    [wire(&a.to_string()), wire(&n.to_string())].concat()
}
fn head(h: OriginHead) -> Vec<u8> {
    let mut b = wire(&h.seq);
    b.push(h.last_op.is_some() as u8);
    if let Some(op) = h.last_op {
        b.extend(wire(&op.epoch));
        b.extend(wire(&op.counter));
    }
    b
}
fn answer(op: u8, b: &[u8], r: Result<Vec<u8>, OriginRefusal>) {
    use OriginRefusal::*;
    let (e, v) = match r {
        Ok(v) => (0, v),
        Err(SourceAssigned) => (301, vec![]),
        Err(IdCollision) => (302, vec![]),
        Err(InvalidCatalog) => (303, vec![]),
        Err(Descriptor) => (304, vec![]),
        Err(ProductLinks { name }) => (305, wire(&name.to_string())),
        Err(NotOpen) => (307, vec![]),
        Err(Damaged) => (308, vec![]),
        Err(RecoveryRequired) => (309, vec![]),
        Err(EditSize(n)) => (310, words(&[u32::try_from(n).unwrap()])),
        Err(KeyPresent { index }) => (311, words(&[u32::try_from(index).unwrap()])),
        Err(KeyMissing { index }) => (312, words(&[u32::try_from(index).unwrap()])),
        Err(InvalidWrite { index, reason }) => (313, words(&[u32::try_from(index).unwrap(), reason as u32 + 1])),
        Err(InvalidWindow(e)) => (314, words(&[e as u32 + 1])),
        _ => unreachable!(),
    };
    emit(op, b, e, &v)
}
impl<'a> OriginInterim<'a> {
    fn admit(d: &'a Descriptor<'a>, a: &'a str, n: &'a str) -> Result<Self, OriginRefusal> {
        let r = RawOrigin::admit(d, a, n);
        answer(
            40,
            &[spec(d), names(a, n), vec![0]].concat(),
            r.as_ref().map(|_| vec![]).map_err(Clone::clone),
        );
        r.map(Self)
    }
    fn uncertain_next(&mut self, outcome: Uncertain) {
        emit(41, &[1 + outcome as u8], 0, &[]);
        self.0.uncertain_next(outcome)
    }
}
impl OriginPort for OriginInterim<'_> {
    fn open(&mut self, a: &str, n: &str) -> Result<OriginHead, OriginRefusal> {
        let r = self.0.open(a, n);
        answer(42, &names(a, n), r.clone().map(head));
        r
    }
    fn head(&self) -> Result<OriginHead, OriginRefusal> {
        let r = self.0.head();
        answer(45, &[], r.clone().map(head));
        r
    }
    fn edit(&mut self, e: Edit) -> EditDelivery {
        let op = e.op;
        let mut b = [
            wire(&e.collection),
            wire(&op.epoch),
            wire(&op.counter),
            head(e.expected_head),
            wire(&(u32::try_from(e.writes.len()).unwrap())),
        ]
        .concat();
        for w in &e.writes {
            match w {
                Write::Add(row) => {
                    b.push(0);
                    b.extend(wire(row))
                }
                Write::Put(row) => {
                    b.push(1);
                    b.extend(wire(row))
                }
                Write::Remove(key) => {
                    b.push(3);
                    b.extend(wire(key))
                }
                Write::Set { key, fields } => {
                    b.push(2);
                    b.extend(wire(key));
                    b.extend(wire(&(u32::try_from(fields.len()).unwrap())));
                    for (n, v) in fields {
                        b.extend(wire(n));
                        b.extend(wire(v));
                    }
                }
            }
        }
        let r = self.0.edit(e);
        match r.clone() {
            EditDelivery::Answer(EditReply::Committed { op: x, head: h }) => {
                assert_eq!(op, x);
                answer(43, &b, Ok(head(h)))
            }
            EditDelivery::Answer(EditReply::Refused { op: x, why }) => {
                assert_eq!(op, x);
                answer(43, &b, Err(why))
            }
            EditDelivery::Reconcile { op: x } => {
                assert_eq!(op, x);
                emit(43, &b, 316, &[])
            }
        }
        r
    }
    fn read(&self, from: &Cut, reverse: bool, limit: usize) -> Result<OriginWindow, OriginRefusal> {
        let r = self.0.read(from, reverse, limit);
        answer(
            44,
            &[wire(from), wire(&reverse), wire(&(u32::try_from(limit).unwrap()))].concat(),
            r.clone().map(|w| [head(w.head), wire(&w.rows)].concat()),
        );
        r
    }
}
pub fn run() {
    cases();
    edges::cases();
    seeds::cases();
}
