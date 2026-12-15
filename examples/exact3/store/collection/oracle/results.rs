// Each test is compiled inside its defining module, first in the reference
// workspace and then in the replacement. Only the binding sees the fault.
// module coverage
#[test]
fn observe_cover() {
    let bytes = [1, 0, 0, 0, 0, 0, 0, 0, 7];
    match Cover::decode(&bytes) {
        Ok(v) => eprintln!("RESULT cover {} {}", v.generation, v.loaded),
        Err(Refusal::DamagedStore) => eprintln!("RESULT cover damaged"),
        Err(_) => panic!("unexpected refusal"),
    }
}
// module origin/records
#[test]
fn observe_origin() {
    let mut bytes = Vec::new();
    for n in [7u64, 11, 13] {
        bytes.extend(n.to_be_bytes());
    }
    match decode_head(Some(&bytes)) {
        Ok(v) => match v.last_op {
            Some(op) => eprintln!("RESULT origin {} {} {}", v.seq, op.epoch, op.counter),
            None => eprintln!("RESULT origin {} none", v.seq),
        },
        Err(OriginRefusal::Damaged) => eprintln!("RESULT origin damaged"),
        Err(_) => panic!("unexpected refusal"),
    }
}
// module reclaim/job
#[test]
fn observe_cut() {
    let change = Change {
        key: [b"ab".as_slice(), &3u64.to_be_bytes()].concat(),
        generation: 3,
    };
    eprintln!("RESULT cut {:?}", change.cut());
}
// module coverage/spans
#[test]
fn observe_intersects() {
    let span = SpanKeys {
        prefix: vec![2],
        lo: vec![1],
        hi: vec![4],
    };
    let mut spans = Spans::default();
    spans.add(&span);
    eprintln!("RESULT intersects {}", spans.intersects(&span));
}
// module point
#[test]
fn observe_forget() {
    let mut writes = Writes::new(None);
    writes.mark(vec![1], Some(vec![2])).unwrap();
    writes.forget_mark(&[1]);
    let batch = writes.finish(false).unwrap();
    eprintln!("RESULT forget {}", batch.entries().count());
}
