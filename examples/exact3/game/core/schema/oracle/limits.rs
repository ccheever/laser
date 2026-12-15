#![recursion_limit = "1024"]
#[cfg(schema_compare)]
use data::Shape;
use data::{DecodeError, Str, Writer};
use exact_game_core::*;
#[cfg(schema_compare)]
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}
#[cfg(schema_compare)]
include!(concat!(env!("SCHEMA_DIR"), "/oracle/adapter/shapes.rs"));

#[derive(Clone, Copy, Data)]
struct TwoStr {
    a: Str<255>,
    b: Str<255>,
}
#[derive(Clone, Copy, Data)]
struct BigRow {
    buf: [u8; 1024],
}
type Eight<T> = Option<Option<Option<Option<Option<Option<Option<Option<T>>>>>>>>;
type Opt64 = Eight<Eight<Eight<Eight<Eight<Eight<Eight<Eight<u8>>>>>>>>;
type Opt65 = Option<Opt64>;
#[derive(Clone, Copy, Data)]
struct Deep64 {
    v: Opt64,
}
components! { saved: [TwoStr, BigRow, Deep64] }

#[cfg(schema_compare)]
fn compare(
    shape: Shape,
    n: u32,
    src: &[u8],
    store: bool,
    payload: u64,
    result: &Result<usize, DecodeError>,
    want: &[u8],
) -> bool {
    let mut header = Writer::new();
    shape.encode(&mut header);
    let mut caps = Vec::new();
    capacities(&shape, &mut caps);
    let mut scratch = vec![0; src.len()];
    let r = gc::gc_registration_read_rows(
        header.as_bytes(),
        &caps,
        n,
        src,
        store,
        payload,
        64,
        &mut vec![0; 8 * caps.len()],
        &mut scratch,
    )
    .unwrap();
    let ok = match result {
        Ok(length) => r.code == 0 && r.written as usize == *length && &scratch[..*length] == want,
        Err(DecodeError::Invalid { at, what }) => {
            r.code == 2
                && r.at as usize == *at
                && r.why
                    == match *what {
                        "table allocation exceeds remaining input budget" => 10,
                        "table row count exceeds remaining input bytes" => 9,
                        "the end of the value" => 5,
                        "no row" => 7,
                        _ => panic!("{what}"),
                    }
        }
        Err(e) => panic!("{e:?}"),
    };
    if !ok {
        eprintln!(
            "DIFF n={n} bytes={} Rust={result:?} K code={} at={} why={} written={}",
            src.len(),
            r.code,
            r.at,
            r.why,
            r.written
        );
    }
    ok
}

struct Cache(u32);
impl engine::DerivedCapability for Cache {
    const NAME: &'static str = "cache";
    fn invalidate(&mut self) {
        self.0 += 1;
    }
}

fn main() {
    let mut cache = Cache(0);
    assert_eq!(cache.checkpoint_cost(), Cost::Bytes(0));
    let checkpoint = cache.checkpoint();
    cache.restore(&*checkpoint);
    assert_eq!(cache.0, 1);
    cache.load(&mut data::Reader::new(&[])).unwrap();
    assert_eq!(cache.0, 2);
    println!("cache {}", cache.0);
    let reg = Registration::new().list(list());
    #[cfg(schema_compare)]
    let mut ok = true;
    for (id, n, src) in [
        (TwoStr::ID, 65, vec![0; 520]),
        (BigRow::ID, 16448, vec![0; 16_842_752]),
        (Deep64::ID, 1, [&[1; 64][..], &[42]].concat()),
    ] {
        let mut dst = Writer::new();
        let result = reg
            .read_rows(id, n, &src, &mut dst)
            .expect("registered saved column");
        println!("{n} {} {result:?}", src.len());
        #[cfg(schema_compare)]
        {
            ok &= compare(
                reg.saved_column(id).unwrap().1,
                n,
                &src,
                true,
                (reg.saved_column(id).unwrap().0.kind)(64).page_bytes(),
                &result,
                dst.as_bytes(),
            );
        }
        if id == Deep64::ID {
            assert_eq!(result, Ok(src.len()));
            assert_eq!(dst.as_bytes(), src);
        } else {
            assert_eq!(
                result,
                Err(DecodeError::Invalid {
                    at: 12,
                    what: "table allocation exceeds remaining input budget"
                })
            );
            assert!(dst.as_bytes().is_empty());
        }
    }
    let bytes = [&[1; 65][..], &[42]].concat();
    let decoded = data::decode::<Opt65>(&bytes).unwrap();
    assert_eq!(data::encode(&decoded), bytes);
    println!("Opt65 {}", bytes.len());
    #[cfg(schema_compare)]
    {
        ok &= compare(
            Opt65::shape(),
            1,
            &bytes,
            false,
            0,
            &Ok(bytes.len()),
            &bytes,
        );
    }
    #[cfg(schema_compare)]
    assert!(ok);
}
