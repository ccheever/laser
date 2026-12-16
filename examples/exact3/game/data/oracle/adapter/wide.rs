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
    let mut data = vec![0u8; edge + 8];
    if std::env::args().nth(1).as_deref() == Some("limit") {
        // The remainder: a shape walk (Shape::decode, Shape::skip,
        // LoadReport::field_bytes) is one K call over at most u32::MAX
        // bytes. A value whose own encoding ends past them is refused as
        // TooLong at the input length, before anything is consumed.
        data[..4].copy_from_slice(&(u32::MAX - 3).to_le_bytes());
        let mut r = Reader::new(&data);
        assert_eq!(Shape::Str(Cap::NONE).skip(&mut r), Err(DecodeError::TooLong { capacity: edge - 1, len: edge + 8 }));
        assert_eq!(r.position(), 0);
        return;
    }
    // F7: typed reads at the front of inputs of 2^32 bytes and more read
    // only what they need, as Rust does.
    let record = Record {
        id: 1,
        name: "",
        fields: vec![Field { tag: 1, name: "a", shape: Shape::U8, default: None }],
        retired: Retired::default(),
    };
    for n in [edge - 1, edge, edge + 1, edge + 8] {
        let input = &data[..n];
        let mut r = Reader::new(input);
        println!("len {n} {:?} {}", r.len(), r.position());
        let mut r = Reader::new(input);
        println!("count {n} {:?} {}", r.count(), r.position());
        let mut r = Reader::new(input);
        println!("str {n} {:?} {}", r.str(), r.position());
        let mut r = Reader::new(input);
        println!("bytes {n} {:?} {}", r.bytes().map(|b| b.len()), r.position());
        let mut r = Reader::new(input);
        println!("section {n} {:?} {}", r.section().map(|s| s.position()), r.position());
        let mut r = Reader::new(input);
        println!("bool {n} {:?} {}", r.bool(), r.position());
        let mut r = Reader::new(input);
        println!("shape {n} {:?} {}", Shape::decode(&mut r), r.position());
        let mut r = Reader::new(input);
        println!("skip {n} {:?} {}", Shape::Bool.skip(&mut r), r.position());
        println!("fields {n} {:?}", LoadReport::field_bytes(&record, input).map(|f| f.len()));
    }
    // A length within the whole rest but not within the first u32::MAX
    // bytes: the check sees the rest.
    data[..4].copy_from_slice(&(u32::MAX - 3).to_le_bytes());
    for n in [edge, edge + 8] {
        let mut r = Reader::new(&data[..n]);
        println!("long len {n} {:?} {}", r.len(), r.position());
        let mut r = Reader::new(&data[..n]);
        println!("long count {n} {:?} {}", r.count(), r.position());
    }
    // A span within the whole rest that ends past the first u32::MAX
    // bytes: K checks the span lent alone.
    for len in [u32::MAX - 3, u32::MAX] {
        data[..4].copy_from_slice(&len.to_le_bytes());
        for n in [edge, edge + 8] {
            let mut r = Reader::new(&data[..n]);
            println!("long bytes {len} {n} {:?} {}", r.bytes().map(|b| b.len()), r.position());
            let mut r = Reader::new(&data[..n]);
            println!("long section {len} {n} {:?} {}", r.section().map(|s| s.rest().len()), r.position());
        }
    }
    data[4] = 0xff;
    let mut r = Reader::new(&data);
    println!("long str {:?} {}", r.str(), r.position());
    data[..5].copy_from_slice(&[0; 5]);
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
    let mut whole = Reader::new(&data);
    println!(
        "drop {:?} {}",
        dropped(1).rewrite(&mut whole, &mut Writer::new()),
        whole.position()
    );
    // F5: a long valid path beside a large unused name. The path's text
    // is short; its buffer must not scale with the name table.
    for (depth, name) in [(255usize, 1usize << 24), (63, 1 << 26)] {
        let mut inner = Shape::Bool;
        for _ in 0..depth {
            inner = Shape::Array(Box::new(inner), 1);
        }
        let big: &'static str = Box::leak("n".repeat(name).into_boxed_str());
        let field = |tag, name, shape| Field { tag, name, shape, default: None };
        let s = Shape::Record(Record {
            id: 5,
            name: "Deep",
            fields: vec![field(0, "x", inner), field(1, big, Shape::U8)],
            retired: Retired::default(),
        });
        let text = s.path_names(&vec![0; depth + 1]);
        println!("path {depth} {} {}", text.len(), text);
    }
    let mut r = Reader::new(&data);
    r.take(edge).unwrap();
    println!("audit step {:?} {}", step(&mut r, 1, &SLOT), r.position());
    println!("overflow {:?} {}", r.take(usize::MAX), r.position());
}
