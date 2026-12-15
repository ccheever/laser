mod typed;
mod bench;
mod native;
mod ports;
mod source;
include!(concat!(env!("S"), "/native/collection.rs"));
use api::{EvolutionError::*, FormatRange as R};
use exact_collection_api as api;

fn rng(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed as u32
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench::run();
    }
    let mut seed = 0x7d529acab78c87c3;
    let mut count = 0;
    for i in 0..10000 {
        let mut pick = || match rng(&mut seed) % 8 {
            0 => u32::MAX,
            1 => rng(&mut seed),
            x => x - 2,
        };
        let [a, b, c, d] = [pick(), pick(), pick(), pick()];
        let range = R::new(a,b);
        assert_eq!(ffi::ca_format_query(a,b,c,false).unwrap(), range.is_valid());
        assert_eq!(ffi::ca_format_query(a,b,c,true).unwrap(), range.reads(c));
        let expected = match R::check_rollback_compatible(R::new(a, b), R::new(c, d)) {
            Ok(()) => 0,
            Err(InvalidRange) => 1,
            Err(RequiresStagedRecovery {
                previous_max_reader,
                next_written,
            }) => {
                assert_eq!((previous_max_reader, next_written), (b, d));
                2
            }
            e => panic!("{e:?}"),
        };
        assert_eq!(ffi::ca_rollback(a, b, c, d).unwrap(), expected, "case {i}");
        count += 1;
    }
    println!("{count} rollback pairs");
    let mut scalars = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut utf8 = [0; 4];
        let s = c.encode_utf8(&mut utf8);
        let mut dst = [0; 32];
        let n = ffi::ca_debug_scalar(s.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], format!("{s:?}").as_bytes(), "U+{:04X}", c as u32);
        scalars += 1;
    }
    println!("{scalars} Unicode scalars");
    shapes(&mut seed);
    digests(&mut seed);
    source::numeric(&mut seed);
    typed::run();
    ports::run();
    native::run();
}

fn shapes(seed: &mut u64) {
    use api::*;
    let mut count = 0;
    for _ in 0..1000 {
        let id = rng(seed);
        let mut fields = Vec::new();
        let mut spec = Vec::new();
        for _ in 0..rng(seed) % 16 {
            let number = rng(seed) % 80;
            let tag = rng(seed) % 6;
            let nullable = rng(seed) % 2 != 0;
            let scalar = [
                Scalar::Unsigned,
                Scalar::Signed,
                Scalar::Number,
                Scalar::Boolean,
                Scalar::Text,
                Scalar::Bytes,
            ][tag as usize];
            fields.push(Field {
                number,
                scalar,
                nullable,
                apart: None,
            });
            spec.extend([number, tag + 1, nullable as u32, 0]);
        }
        let c = Collection {
            id,
            holding: Holding::Resident,
            shape: 1,
            version: 1,
            fields: &fields,
            primary: &[],
            order: &[],
            prefix_len: 0,
        };
        let mut h = [0; 128];
        let k = ffi::ca_digest_fields(id, &spec, &mut h).unwrap();
        match shape_digest_by_field_number(&c) {
            Ok(x) => assert_eq!((h[1], k), (0, x)),
            Err(DescriptorError::DuplicateField(a, b)) => {
                assert_eq!(h[1..4], [103, a as u64, b as u64])
            }
            _ => unreachable!(),
        }
        count += 1;
    }
    println!("{count} field digests");
}

fn digests(seed: &mut u64) {
    let mut count = 0;
    for n in 0..1024 {
        let input: Vec<_> = (0..n % 7)
            .map(|_| {
                (0..rng(seed) % 144)
                    .map(|_| char::from_u32(rng(seed) % 0xd800).unwrap())
                    .collect::<String>()
            })
            .collect();
        let k = ffi::ca_digest_id(
            input.concat().as_bytes(),
            &input.iter().map(|s| u32::try_from(s.len()).unwrap()).collect::<Vec<_>>(),
        )
        .unwrap();
        let mut state = [0; 25];
        for part in &input {
            assert_eq!(ffi::ca_digest_part(false, part.len() as u64, part.as_bytes(), &mut state).unwrap(), 0);
        }
        assert_eq!(ffi::ca_digest_part(true, 0, &[], &mut state).unwrap(), k);
        assert_eq!(
            k,
            api::digest_id(input.iter().map(String::as_str)).unwrap() as u64
        );
        count += 1;
    }
    println!("{count} SHA-256 IDs");
}
