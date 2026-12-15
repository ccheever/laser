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
#[derive(Clone, Data)]
struct Ledger {
    entries: PagedMap<u32, u32>,
}

#[derive(Clone, Copy)]
struct Limit(u32);
impl data::SavedField for Limit {
    const INLINE: bool = true;
}
impl Data for Limit {
    fn shape() -> data::Shape {
        u32::shape()
    }
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
    fn decode(r: &mut data::Reader) -> Result<Self, DecodeError> {
        let at = r.position();
        let value = u32::decode(r)?;
        if value > 1000 {
            return Err(DecodeError::Invalid {
                at,
                what: "a limit of at most 1000",
            });
        }
        Ok(Self(value & !1))
    }
}
#[derive(Clone, Copy, Data)]
struct Holder {
    v: Limit,
}

// Looking up a saved column constructs its kind for the shape. Only
// nonempty runs may construct the second kind for the scratch store.
fn kind_calls() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let column = ColumnEntry {
        kind: |rows| {
            CALLS.fetch_add(1, Ordering::Relaxed);
            (list().columns[0].kind)(rows)
        },
        ..list().columns[0]
    };
    let tracked = Box::leak(Box::new(List {
        columns: Box::leak(Box::new([column])),
        ..*list()
    }));
    let reg = Registration::new().list(tracked);
    for (n, input) in [(0, &[][..]), (0, &[1][..]), (1, &[][..])] {
        CALLS.store(0, Ordering::Relaxed);
        let result = reg.read_rows(TwoStr::ID, n, input, &mut Writer::new());
        println!("kinds {n} {result:?} {}", CALLS.load(Ordering::Relaxed));
    }
}

fn custom_rows(reg: &Registration) {
    for (id, count, input) in [
        (Ledger::ID, 1, vec![2u32, 1, 10, 2, 20]),
        (Ledger::ID, 1, vec![2, 2, 20, 1, 10]),
        (Ledger::ID, 1, vec![2, 5, 1, 5, 2]),
        (Holder::ID, 1, vec![1001]),
        (Holder::ID, 1, vec![7]),
        (Holder::ID, 1, vec![6]),
        (Holder::ID, 1, vec![1000]),
        (Holder::ID, 2, vec![7, 1001]),
        (Holder::ID, 2, vec![1001, 7, 6]),
    ] {
        let bytes: Vec<_> = input.iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut dst = Writer::new();
        dst.raw(&[99]);
        let result = reg.read_rows(id, count, &bytes, &mut dst).unwrap();
        println!("custom {input:?} {result:?} {:?}", dst.as_bytes());
    }
}
components! { saved: [TwoStr, BigRow, Deep64, Ledger, Holder] }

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
    if std::env::args().nth(1).as_deref() == Some("--runs") {
        return generated_rows(&Registration::new().list(list()));
    }
    let mut cache = Cache(0);
    assert_eq!(cache.checkpoint_cost(), Cost::Bytes(0));
    let checkpoint = cache.checkpoint();
    cache.restore(&*checkpoint);
    assert_eq!(cache.0, 1);
    cache.load(&mut data::Reader::new(&[])).unwrap();
    assert_eq!(cache.0, 2);
    println!("cache {}", cache.0);
    let reg = Registration::new().list(list());
    kind_calls();
    custom_rows(&reg);
    #[cfg(schema_compare)]
    let mut ok = true;
    for (id, n, src) in [
        (TwoStr::ID, 64, vec![0; 512]),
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
        if id == Deep64::ID || n == 64 {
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

// Drive the public interface in both binaries. Compare the complete result,
// including the prefix already present in the caller's writer on refusal.
fn generated_rows(reg: &Registration) {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut state = 0x375d4e31u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut input = Vec::new();
    for i in 0..1_000_000 {
        input.clear();
        let ledger = i % 16 == 0;
        let n = if i % 509 == 1 {
            63 + next() % 4
        } else {
            next() % 4
        };
        for _ in 0..n {
            if ledger {
                let pairs = next() % 5;
                input.extend(pairs.to_le_bytes());
                for _ in 0..pairs {
                    input.extend((next() % 5).to_le_bytes());
                    input.extend(next().to_le_bytes());
                }
            } else {
                input.extend((next() % 1250).to_le_bytes());
            }
        }
        match next() % 9 {
            0 => input.truncate(next() as usize % (input.len() + 1)),
            1 => input.push(next() as u8),
            2 if !input.is_empty() => input[0] = next() as u8,
            _ => {}
        }
        let id = if ledger { Ledger::ID } else { Holder::ID };
        let mut dst = Writer::new();
        dst.raw(&[99]);
        let result = reg.read_rows(id, n, &input, &mut dst).unwrap();
        writeln!(out, "{result:?} {:?} {id} {n} {input:?}", dst.as_bytes()).unwrap();
    }
    out.flush().unwrap();
}
