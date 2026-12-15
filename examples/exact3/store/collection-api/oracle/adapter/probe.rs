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
    println!("{}", DurabilityClass::SoleCopyLocal.is_sole_copy());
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
        let bounds = (std::ops::Bound::Included(&63), std::ops::Bound::Excluded(&end));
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
    limits::exercise();
    source_client::exercise();
    ports_client::exercise();
}
