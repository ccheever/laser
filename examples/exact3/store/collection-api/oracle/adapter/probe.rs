// Compile this same client against the untouched and the integrated crate.
use exact_collection_api::*;
mod limits;
#[allow(dead_code, unused_imports)]
mod source_client {
    include!("views.rs");
    include!(concat!(
        env!("RUST_TREE"),
        "/store/collection-api/tests/source.rs"
    ));
    pub fn exercise() {
        println!("{:?}", convert_one(Scalar::Signed, "-42e0"));
        println!("{:?}", convert_one(Scalar::Text, "a\0b"));
        println!("{:?}", convert_one(Scalar::Text, &"\0".repeat(502)));
    }
}
#[allow(dead_code, unused_imports)]
mod ports_client {
    include!(concat!(env!("S"), "/ports.rs"));
    fn sweep<T: Record>(_: &Descriptor, _: &[u8]) {}
    pub fn exercise() {
        println!("{:?}", SCHEMA.validate());
        let bad = Descriptor {
            sources: &[],
            collections: &[COLLECTION],
        };
        println!("{:?}", bad.validate());
        println!("{:?}", bad.validate_with_local_collections());
        println!("{:?}", shape_digest_by_field_number(&COLLECTION));
        let bad_delta = Delta {
            collection: 10,
            edit: DeltaEdit::Put(row(1, "a", 1)),
        };
        println!("{:?}", bad_delta.validate(&SCHEMA));
        println!("{:?}", COLLECTION.position(&row(2, "A\0β", -42)));
        println!("{:?}", SCHEMA.bound(8, 9).map(|c| c.id));
        println!("{:?}", order_component(&Value::Text("x\0y".into())));
        let nan = Demand {
            collection: 9,
            prefix: vec![Value::Boolean(true)],
            anchor: Anchor::Start,
            before: 1,
            after: 1,
            velocity_rows_per_second: f64::NAN,
        };
        println!("{:?} {:?}", nan.validate(&SCHEMA), encode(&SCHEMA, &nan));
        let bad = Delta {
            collection: 10,
            edit: DeltaEdit::Remove(vec![Value::Number(f64::NAN)]),
        };
        println!("{:?}", bad.validate(&SCHEMA));
        cases();
    }
}

fn primitive<T: Wire + std::fmt::Debug>(v: T) {
    let mut bytes = vec![];
    v.write(&mut bytes).unwrap();
    let mut input = bytes.as_slice();
    let value = T::read(&mut input);
    println!("{bytes:?} {value:?} {}", input.len());
}

fn envelope() {
    for s in [&[1, 2][..], &[1, 1], &[1, 8], &[1], &[0, 2]] {
        println!(
            "{:?} {:?}",
            decode_structure::<Batch>(s),
            decode_structure::<Receipt>(s)
        );
        println!(
            "{:?} {:?}",
            decode::<Batch>(&Descriptor::default(), s),
            decode::<Receipt>(&Descriptor::default(), s)
        );
    }
}

fn session() {
    use origin::OriginPort;
    let c = Collection {
        id: origin::collection_id("example", "123").unwrap(),
        holding: Holding::Windowed,
        shape: 1,
        version: 1,
        fields: &[Field {
            number: 1,
            scalar: Scalar::Text,
            nullable: false,
            apart: None,
        }],
        primary: &[1],
        order: &[Projection {
            field: 1,
            descending: false,
        }],
        prefix_len: 0,
    };
    let schema = Descriptor {
        sources: &[],
        collections: &[c],
    };
    let mut session = origin::OriginInterim::admit(&schema, "example", "123").unwrap();
    println!(
        "{:?} {:?} {:?}",
        session.head(),
        session.open("example", "123"),
        session.head()
    );
}

fn main() {
    fn shared<T: Send + Sync>() {}
    shared::<origin::OriginInterim<'static>>();
    if std::env::args().nth(1).is_some() {
        return source_client::generated();
    }
    println!("{:?}", digest_id(["example", "123"]));
    println!("{:?}", origin::collection_id("example", "123"));
    println!("{:?}", field_key(b"abcdefg", 0x11223344));
    println!("{}", DescriptorError::DuplicateField(7, 3));
    println!("{:?}", decode_structure::<Delta>(&[3, 2]));
    let r = FormatRange::new(1, 2);
    println!(
        "{} {} {:?}",
        r.is_valid(),
        r.reads(2),
        FormatRange::check_rollback_compatible(r, FormatRange::new(1, 3))
    );
    for class in [
        DurabilityClass::SoleCopyLocal,
        DurabilityClass::Synced { source: 1 },
    ] {
        println!("{} {}", class.is_sole_copy(), class.is_sourced());
    }
    println!(
        "{} {:?}",
        Refusal::Busy.remedy(),
        store_refusal(exact_store_api::Refusal::Full)
    );
    println!("{:?}", Vec::<u8>::read(&mut &[0, 0, 0, 2, 1][..]));
    println!("{:?}", Vec::<u8>::read(&mut &[0, 0, 0, 2, 1, 2][..]));
    println!("{:?}", Vec::<bool>::read(&mut &[0, 0, 0, 2, 2][..]));
    println!("{}", Layout::is_paged(&[0; 54]));
    let mut map = ordered::Map::<u32, u32>::new();
    for x in 0..80 {
        map.insert(x, x * 3);
    }
    for end in [64, 65] {
        let bounds = (
            std::ops::Bound::Included(&63),
            std::ops::Bound::Excluded(&end),
        );
        println!("{:?}", map.range(bounds).collect::<Vec<_>>());
    }
    map.retain(|key, _| *key != 5);
    println!(
        "{:?}",
        map.range((std::ops::Bound::Excluded(&3), std::ops::Bound::Included(&8)))
            .collect::<Vec<_>>()
    );
    println!(
        "{}",
        origin::OriginRefusal::ProductLinks {
            name: "é\n".into()
        }
    );
    println!(
        "{:?}",
        origin::check_catalog(&Descriptor::default(), "a", "b", false).map(|c| c.id)
    );
    primitive(1u8);
    primitive(2u32);
    primitive(3u64);
    primitive(-4i64);
    primitive(5.5f64);
    primitive(true);
    primitive(String::from("typed"));
    for coverage in [Coverage::Hole, Coverage::Loaded] {
        let mark = Mark {
            span: Span {
                prefix: vec![],
                lo: Cut::Low,
                hi: Cut::High,
            },
            coverage,
        };
        primitive(mark.clone());
        primitive(DeltaEdit::Mark(mark));
    }
    envelope();
    session();
    limits::exercise();
    source_client::exercise();
    ports_client::exercise();
}
