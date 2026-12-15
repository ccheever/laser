// A zeroed virtual allocation lets us cross 2^32 without touching 4 GiB.
use exact_game_data::*;
static SLOT: [Slot; 1] = [Slot {
    tag: 7,
    name: "x",
    shape: u8::shape,
    skip: skip::<u8>,
    default: None,
}];
fn main() {
    let edge = 1usize << 32;
    let data = vec![0u8; edge + 8];
    let mut wire = Wire::default();
    wire.record(1, &[7]);
    for at in [edge - 2, edge - 1, edge, edge + 1] {
        let input = &data[..at + 1];
        let mut r = Reader::new(input);
        r.take(at).unwrap();
        let answer = step(&mut r, 1, &SLOT);
        println!("step {answer:?} {}", r.position());
        let mut r = Reader::new(&data);
        r.take(at).unwrap();
        let mut w = Writer::new();
        let answer = renamed(1, 2).rewrite(&mut r, &mut w);
        println!("rename {answer:?} {} {:?}", r.position(), w.as_bytes());
        let mut r = Reader::evolving(&data, &wire);
        r.take(at).unwrap();
        let mut cursor = Cursor::default();
        cursor.plan(&mut r, 1, &SLOT).unwrap();
        let answer = cursor.field::<u8>(&mut r);
        cursor.finish(&mut r);
        println!(
            "plan {answer:?} {} {:?} {:?}",
            r.position(),
            r.bool(),
            r.finish()
        );
    }
    let mut r = Reader::new(&data);
    r.take(edge).unwrap();
    println!("audit step {:?} {}", step(&mut r, 1, &SLOT), r.position());
    println!("overflow {:?} {}", r.take(usize::MAX), r.position());
}
