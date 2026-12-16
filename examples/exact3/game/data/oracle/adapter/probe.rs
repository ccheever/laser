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
fn eight(w: &mut Writer) {
    w.u8(99);
}
// Optional reads: present (tag 7), absent with a default codec (tag 8)
// and absent without one (tag 9).
static OPTIONAL: [Slot; 3] = [
    Slot { tag: 7, name: "x", shape: u8::shape, skip: skip::<u8>, default: None },
    Slot { tag: 8, name: "y", shape: u8::shape, skip: skip::<u8>, default: Some(eight) },
    Slot { tag: 9, name: "z", shape: u8::shape, skip: skip::<u8>, default: None },
];
struct Tagged;
impl Data for Tagged {
    fn encode(&self, w: &mut Writer) {
        w.u32(5);
        w.u8(42);
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        step_variant(r, u64::MAX, &ALTS)?;
        Ok(Self)
    }
    fn shape() -> Shape {
        Shape::Enum(Enum {
            id: u64::MAX,
            name: "Tagged",
            variants: variants(&ALTS),
        })
    }
}
fn main() {
    let typed = migrate::<Tagged, Tagged>(Some);
    println!(
        "ids {} {:?} {} {} {}",
        typed.source(),
        typed.destination(),
        record_id(&Tagged::shape()),
        record_id(&Shape::Option(Box::new(Tagged::shape()))),
        record_id(&Shape::U8)
    );
    let mut out = Writer::new();
    println!(
        "enum {:?} {:?}",
        typed.rewrite(&mut Reader::new(&[5, 0, 0, 0, 42]), &mut out),
        out.as_bytes()
    );
    for retired in [false, true] {
        let mut saved = Wire::default();
        saved
            .record_fields(
                1,
                &[WireField {
                    tag: 7,
                    skip: retired.then_some(Shape::U8),
                }],
            )
            .unwrap();
        let mut input = Reader::evolving(&[1], &saved);
        println!(
            "retired {retired} {:?} {}",
            step(&mut input, 1, &SLOTS),
            input.position()
        );
    }
    let mut wrong = Reader::new(&[8, 0, 0, 0, 0]);
    println!(
        "unknown {:?} {}",
        step_variant(&mut wrong, 9, &ALTS),
        wrong.position()
    );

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
    // A saved variant field that the current variant retired: its plan is
    // filed under variant_id(9, 5), and a wrong id leaves no plan there.
    let mut old_variants = variants(&ALTS);
    old_variants[0].fields.push(Field {
        tag: 12,
        name: "gone",
        shape: Shape::U16,
        default: None,
    });
    old_variants[0].retired = Retired::default();
    let old_enum = Shape::Enum(Enum {
        id: 9,
        name: "E",
        variants: old_variants,
    });
    let mut evolved = Wire::default();
    println!(
        "variant plan {:?} {:?} {:?}",
        old_enum.evolved(&e, 9, &mut evolved),
        Reader::evolving(&[], &evolved).saved_fields(variant_id(9, 5)),
        Reader::evolving(&[], &evolved).saved_fields(variant_id(9, 5) ^ 1)
    );
    let mut load = LoadReport::default();
    println!("{:?}", LoadReport::field_bytes(&rec, &[33]));
    load.record(4, true, false, false);
    load.field(4, 7, true, false, false);
    println!("added {}", load.defaults(4, &rec, &rec, &rec));
    println!("removed {}", load.removed_fields(4, &rec.fields));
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
    // Names along caller paths, through options deeper than the wire
    // limit, repeated items, variants and past a leaf.
    let mut named = rec.clone();
    named.fields[0].name = "first";
    let mut deep = Shape::Record(named.clone());
    for _ in 0..70 {
        deep = Shape::Option(Box::new(deep));
    }
    let tag = named.fields[0].tag;
    let listed = Shape::Seq(Box::new(Shape::Record(named.clone())), Cap::NONE);
    for (s, path) in [
        (&deep, vec![tag]),
        (&deep, vec![tag, 9, tag]),
        (&listed, vec![0, tag]),
        (&Tagged::shape(), vec![5, 7]),
        (&Tagged::shape(), vec![6, 7]),
        (&Shape::U8, vec![]),
    ] {
        println!("path {:?} {}", path, s.path_names(&path));
    }
    // Each adapter call site, reached once (oracle/adapter/bypass.py).
    let mut wire = Wire::default();
    wire.record(4, &[7]);
    let mut r = Reader::evolving(&[77, 5], &wire);
    println!("missing {:?}", Cursor::default().plan(&mut r, 4, &OPTIONAL));
    let mut r = Reader::evolving(&[77, 5], &wire);
    let mut cursor = Cursor::default();
    cursor.plan(&mut r, 4, &OPTIONAL[..2]).unwrap();
    let x = cursor.or_default::<u8>(&mut r);
    let y = cursor.or_default::<u8>(&mut r);
    cursor.finish(&mut r);
    println!("optional {x:?} {y:?} {} {:?}", r.position(), r.finish());
    let mut r = Reader::new(&[6, 1]);
    println!("unplanned {:?} {}", Cursor::default().or_default::<u8>(&mut r), r.position());
    for bytes in [&[3, 0, 0, 0, 1, 2, 3][..], &[9, 0, 0, 0, 1], &[1, 0]] {
        let mut r = Reader::new(bytes);
        println!("len {:?} {}", r.len(), r.position());
    }
    for bytes in [&[0][..], &[1], &[2], &[]] {
        let mut r = Reader::new(bytes);
        println!("bool {:?} {}", r.bool(), r.position());
    }
    let mut w = Writer::new();
    w.bytes(&[1, 2, 3]);
    w.bytes(&[]);
    println!("bytes {:?}", w.as_bytes());
    for bytes in [&[2, 0, 0, 0, 8, 9][..], &[1, 0, 0, 0, 4], &[3, 0, 0, 0, 1, 2, 3]] {
        let mut r = Reader::new(bytes);
        match Seq::<u8, 2>::decode(&mut r) {
            Ok(mut seq) => {
                let mut w = Writer::new();
                seq.encode(&mut w);
                seq.clear();
                seq.encode(&mut w);
                println!("seq {:?} {:?} {}", w.as_bytes(), seq.pop(), r.position());
            }
            Err(e) => println!("seq {e:?} {}", r.position()),
        }
    }
    let mut long = rec.clone();
    long.fields[0].name = "a_field_name_longer_than_the_sixty_four_bytes_a_path_buffer_starts_with";
    let tag = long.fields[0].tag;
    println!("long path {}", Shape::Record(long).path_names(&[tag]));
    std::panic::set_hook(Box::new(|_| {}));
    let p = std::panic::catch_unwind(|| Writer::new().len(limit + 1)).unwrap_err();
    println!("{}", p.downcast_ref::<String>().unwrap());
    let a = std::panic::catch_unwind(|| refusal::clamp_f32(1., 2., 1.)).unwrap_err();
    let b = std::panic::catch_unwind(|| refusal::clamp_f64(1., f64::NAN, 0.)).unwrap_err();
    for p in [a, b] {
        println!("{}", p.downcast_ref::<String>().unwrap());
    }
}
