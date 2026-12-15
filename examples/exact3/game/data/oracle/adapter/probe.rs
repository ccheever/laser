// Same client is linked twice, first to stock Rust and then to the overlay.
use exact_game_data::*;
static SLOTS: [Slot; 1] = [Slot {
    tag: 7,
    name: "x",
    shape: u8::shape,
    skip: skip::<u8>,
    default: None,
}];
static ALTS: [Alt; 1] = [Alt {
    id: 4,
    tag: 5,
    name: "a",
    slots: &SLOTS,
    retired: &[12],
    planned: true,
}];
fn main() {
    println!(
        "{:?}",
        (
            decimal(71),
            signed(-33),
            hex16(0xabc),
            text(&["a", "é"]),
            find("xy", "y"),
            replace("aba", "a", "c")
        )
    );
    let mut hash = Hasher::new();
    hash.raw(b"abc");
    hash.u64(17);
    hash.bytes(b"q");
    hash.str("x");
    println!("{}", hash.finish());
    let mut w = Writer::new();
    w.f32(0.5);
    w.f64(-0.0);
    w.section(|w| w.str("ok"));
    let mut r = Reader::new(w.as_bytes());
    println!(
        "{:?} {:?} {:?}",
        r.f32(),
        r.f64(),
        r.section().unwrap().str()
    );
    r.finish().unwrap();
    println!("{}", r.u8().unwrap_err());
    println!(
        "{:?} {:?}",
        decode::<Vec<u8>>(&[1, 0, 0, 0, 5]),
        decode::<Vec<u16>>(&[1, 0, 0, 0, 1, 2])
    );
    println!("{:?}", Str::<4>::new("txt"));
    let mut seq = Seq::<u16, 1>::new();
    seq.push(91).unwrap();
    println!(
        "{:?} {:?}",
        seq.pop(),
        Seq::<u16, 1>::skip(&mut Reader::new(&[0; 4]))
    );
    let mut sorted = [3, 2, 3, 1];
    shared_sort_by_key(&mut sorted, |x| *x as u64);
    println!("{sorted:?}");
    println!(
        "{} {}",
        refusal::clamp_f32(-4., 1., 2.),
        refusal::clamp_f64(4., 1., 2.)
    );
    refusal::Refusal {
        code: "E0001",
        arguments: vec![1u32.into()],
    }
    .write(|b| {
        println!("{b:?}");
        Ok::<_, ()>(())
    })
    .unwrap();
    let fields = fields(&SLOTS);
    let rec = Record {
        id: 4,
        name: "R",
        fields,
        retired: Retired::default(),
    };
    let s = Shape::Record(rec.clone());
    let mut shape = Writer::new();
    s.encode(&mut shape);
    let saved = Shape::decode(&mut Reader::new(shape.as_bytes())).unwrap();
    println!("{saved:?} {}", saved.least());
    saved.skip(&mut Reader::new(&[3])).unwrap();
    let mut wire = Wire::default();
    saved.evolved(&s, 4, &mut wire).unwrap();
    wire.record(4, &[7]);
    let mut r = Reader::evolving(&[77], &wire);
    let mut cursor = Cursor::default();
    cursor.plan(&mut r, 4, &SLOTS).unwrap();
    println!("field {:?}", cursor.field::<u8>(&mut r));
    cursor.finish(&mut r);
    r.finish().unwrap();
    step_variant(&mut Reader::new(&[5, 0, 0, 0, 7]), 2, &ALTS).unwrap();
    let e = Shape::Enum(Enum {
        id: 9,
        name: "E",
        variants: variants(&ALTS),
    });
    let mut output = Writer::new();
    e.encode(&mut output);
    println!("{e:?} {:?}", output.as_bytes());
    let mut load = LoadReport::default();
    println!("{:?}", LoadReport::field_bytes(&rec, &[33]));
    load.record(4, true, false, false);
    load.field(4, 7, true, false, false);
    load.defaults(4, &rec, &rec, &rec);
    load.removed_fields(4, &rec.fields);
    println!("{:?}", load);
    for step in [
        migrate::<u8, u16>(|x| Some(u16::from(x) + 1)),
        renamed(4, 5),
        dropped(7),
    ] {
        let mut out = Writer::new();
        let done = step.rewrite(&mut Reader::new(&[19]), &mut out);
        println!(
            "{done:?} {:?} {:?} {:?}",
            step.source(),
            step.destination(),
            out.as_bytes()
        );
    }

    println!(
        "{:?}",
        repeat(&mut Reader::new(&[]), usize::MAX, skip::<u8>)
    );
    let mut wide = rec.clone();
    wide.fields.push(wide.fields[0].clone());
    println!("{:?}", LoadReport::field_bytes(&wide, &[11, 22]));
    let mut deep = Shape::U8;
    for _ in 0..100 {
        deep = Shape::Array(Box::new(deep), 1);
    }
    println!("{:?}", deep.skip(&mut Reader::new(&[1])));
    let mut nested = rec.clone();
    nested.fields[0].shape = deep;
    println!("{:?}", LoadReport::field_bytes(&nested, &[33]));
    let limit = u32::MAX as usize;
    let mut full = Writer::new();
    full.len(limit);
    println!("{:?}", full.as_bytes());
    println!(
        "{}",
        DecodeError::TooLong {
            capacity: limit,
            len: limit + 1
        }
    );
    println!("{}", DecodeError::End { at: usize::MAX });
    std::panic::set_hook(Box::new(|_| {}));
    let p = std::panic::catch_unwind(|| Writer::new().len(limit + 1)).unwrap_err();
    println!("{}", p.downcast_ref::<String>().unwrap());
    let a = std::panic::catch_unwind(|| refusal::clamp_f32(1., 2., 1.)).unwrap_err();
    let b = std::panic::catch_unwind(|| refusal::clamp_f64(1., f64::NAN, 0.)).unwrap_err();
    for p in [a, b] {
        println!("{}", p.downcast_ref::<String>().unwrap());
    }
}
