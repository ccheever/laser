//! Test driver only. The oracle links the unmodified library and has no K dependency.
use api::*;
use exact_collection_api as api;
use std::cell::RefCell;
use std::io::Write;

thread_local! {
    static FILE: RefCell<std::io::BufWriter<std::fs::File>>=RefCell::new(
        std::io::BufWriter::new(std::fs::File::create(concat!(env!("S"),"/vectors")).unwrap()));
}

fn emit(op: u8, input: &[u8], error: u32, answer: &[u8]) {
    FILE.with_borrow_mut(|f| {
        f.write_all(&[op]).unwrap();
        for n in [input.len() as u32, error, answer.len() as u32] {
            f.write_all(&n.to_le_bytes()).unwrap();
        }
        f.write_all(input).unwrap();
        f.write_all(answer).unwrap();
    });
}

fn words(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn spec(d: &Descriptor) -> Vec<u8> {
    let mut x = vec![d.collections.len() as u32];
    for c in d.collections {
        x.extend([
            c.id,
            c.holding as u32,
            c.shape,
            c.version,
            c.prefix_len as u32,
            c.fields.len() as u32,
        ]);
        for f in c.fields {
            x.extend([
                f.number,
                f.scalar as u32 + 1,
                f.nullable as u32,
                f.apart.is_some() as u32,
            ]);
        }
        x.push(c.primary.len() as u32);
        x.extend(c.primary);
        x.push(c.order.len() as u32);
        for p in c.order {
            x.extend([p.field, p.descending as u32]);
        }
    }
    x.push(d.sources.len() as u32);
    for s in d.sources {
        x.extend([s.id, s.collections.len() as u32]);
        x.extend(s.collections);
    }
    [words(&[x.len() as u32]), words(&x)].concat()
}

fn schema(d: &Descriptor, local: bool) -> Result<(), DescriptorError> {
    use DescriptorError::*;
    let result = if local {
        d.validate_with_local_collections()
    } else {
        d.validate()
    };
    let tuple = match result {
        Ok(()) => [0; 4],
        Err(DuplicateSource(a)) => [101, a, 0, 0],
        Err(DuplicateCollection(a)) => [102, a, 0, 0],
        Err(DuplicateField(a, b)) => [103, a, b, 0],
        Err(MissingField(a, b)) => [104, a, b, 0],
        Err(NullableProjection(a, b)) => [105, a, b, 0],
        Err(ApartField(a, b)) => [106, a, b, 0],
        Err(ApartCount(a)) => [107, a, 0, 0],
        Err(EmptyPrimary(a)) => [108, a, 0, 0],
        Err(InvalidPrefix(a)) => [109, a, 0, 0],
        Err(UnknownCollection(a, b)) => [110, a, b, 0],
        Err(DuplicateOwner(a, b, c)) => [111, a, b, c],
        Err(MissingOwner(a)) => [112, a, 0, 0],
        _ => unreachable!(),
    };
    emit(6 + local as u8, &spec(d), tuple[0], &words(&tuple[1..]));
    result
}
fn wire<T: Wire>(v: &T) -> Vec<u8> {
    let mut b = vec![];
    v.write(&mut b).unwrap();
    b
}
fn invalid(op: u8, input: &[u8], r: Result<Vec<u8>, Invalid>) {
    match r {
        Ok(x) => emit(op, input, 0, &x),
        Err(e) => emit(op, input, e as u32 + 1, &[]),
    }
}

mod ports {
    use super::{decode_structure, encode, ObservedSchema};
    use super::{invalid, spec, wire};
    include!(concat!(env!("S"), "/ports_observed.rs"));
    fn sweep<T: Record>(schema: &Descriptor, b: &[u8]) {
        let one = |bytes: &[u8]| {
            invalid(
                10 + T::TAG,
                bytes,
                exact_collection_api::decode_structure::<T>(bytes)
                    .map(|v| [vec![1, T::TAG], wire(&v)].concat()),
            );
            invalid(
                20 + T::TAG,
                &[spec(schema), bytes.to_vec()].concat(),
                exact_collection_api::decode::<T>(schema, bytes).and_then(|v| encode(schema, &v)),
            );
        };
        one(b);
        for i in 0..b.len() {
            one(&b[..i])
        }
        one(&[b, &[0]].concat());
        let mut seed = 0x9e3779b97f4a7c15u64;
        for _ in 0..3 {
            let mut v = b.to_vec();
            v[super::next(&mut seed) as usize % b.len()] ^= super::next(&mut seed) as u8;
            one(&v);
        }
    }
    fn decode<T: Record>(d: &Descriptor, bytes: &[u8]) -> Result<T, Invalid> {
        let r = exact_collection_api::decode::<T>(d, bytes);
        invalid(
            20 + T::TAG,
            &[spec(d), bytes.to_vec()].concat(),
            r.as_ref()
                .map(|v| [vec![1, T::TAG], wire(v)].concat())
                .map_err(|e| *e),
        );
        r
    }
    fn order_component(v: &Value) -> Result<Vec<u8>, Invalid> {
        let r = exact_collection_api::order_component(v);
        let mut input = vec![];
        match v {
            Value::Number(x) => {
                input.push(3);
                input.extend(x.to_bits().to_be_bytes());
            }
            _ => input = wire(v),
        }
        invalid(8, &input, r.clone());
        r
    }
    pub fn extra() {
        for d in [
            SCHEMA,
            Descriptor {
                sources: &[],
                ..SCHEMA
            },
            Descriptor {
                sources: &[Source {
                    id: 8,
                    collections: &[9, 9],
                }],
                ..SCHEMA
            },
        ] {
            for local in [false, true] {
                let _ = super::schema(&d, local);
            }
        }
        let _ = order_component(&Value::Null);
        for size in [0, 1, 511, 512, 1022, 1023, 1024] {
            for x in [0, 255] {
                let _ = order_component(&Value::Bytes(vec![x; size]));
            }
        }
    }
}

fn next(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s as u32
}

fn basics() {
    let mut seed = 0x7d529acab78c87c3;
    let rollback = |a, b, c, d| {
        use EvolutionError::*;
        let error = match FormatRange::check_rollback_compatible(
            FormatRange::new(a, b),
            FormatRange::new(c, d),
        ) {
            Ok(()) => 0,
            Err(InvalidRange) => 1,
            Err(RequiresStagedRecovery {
                previous_max_reader,
                next_written,
            }) => {
                assert_eq!((b, d), (previous_max_reader, next_written));
                2
            }
            _ => unreachable!(),
        };
        emit(1, &words(&[a, b, c, d]), error, &[]);
    };
    rollback(1, 1, 2, 2);
    rollback(1, 2, 2, 2);
    rollback(0, 1, 1, 1);
    let mut pick = || match next(&mut seed) % 8 {
        0 => u32::MAX,
        1 => next(&mut seed),
        x => x - 2,
    };
    for _ in 0..128 {
        rollback(pick(), pick(), pick(), pick());
    }
    let shape = |id: u32, s: &[u32]| {
        let fields: Vec<_> = s
            .chunks_exact(4)
            .map(|x| Field {
                number: x[0],
                scalar: [
                    Scalar::Unsigned,
                    Scalar::Signed,
                    Scalar::Number,
                    Scalar::Boolean,
                    Scalar::Text,
                    Scalar::Bytes,
                ][x[1] as usize - 1],
                nullable: x[2] != 0,
                apart: None,
            })
            .collect();
        let c = Collection {
            id,
            holding: Holding::Resident,
            shape: 1,
            version: 1,
            fields: &fields,
            primary: &[1],
            order: &[Projection {
                field: 1,
                descending: false,
            }],
            prefix_len: 0,
        };
        let input = [words(&[id]), words(s)].concat();
        match shape_digest_by_field_number(&c) {
            Ok(x) => emit(2, &input, 0, &x.to_le_bytes()),
            Err(DescriptorError::DuplicateField(a, b)) => emit(2, &input, 103, &words(&[a, b])),
            _ => unreachable!(),
        }
    };
    for s in [
        &[1, 5, 0, 0, 2, 5, 0, 0, 5, 4, 1, 0][..],
        &[1, 5, 0, 0, 5, 4, 1, 0, 2, 5, 0, 0],
        &[0, 5, 0, 0],
        &[1, 5, 0, 0, 2, 5, 0, 0],
        &[1, 5, 0, 0, 3, 5, 0, 0],
    ] {
        shape(7, s);
    }
    for _ in 0..64 {
        let mut s = vec![];
        for _ in 0..next(&mut seed) % 10 {
            s.extend([
                next(&mut seed) % 20,
                next(&mut seed) % 6 + 1,
                next(&mut seed) % 2,
                0,
            ]);
        }
        shape(next(&mut seed), &s);
    }
    let digest = |parts: &[&str]| {
        let mut b = words(&[parts.len() as u32]);
        for part in parts {
            b.extend(words(&[part.len() as u32]));
        }
        b.extend(parts.concat().bytes());
        emit(
            3,
            &b,
            0,
            &digest_id(parts.iter().copied()).unwrap().to_le_bytes(),
        );
    };
    digest(&["dev.exact.notes", "notes"]);
    digest(&["dev.exact.note", "snotes"]);
    digest(&[]);
    for n in [0, 1, 47, 48, 55, 56, 63, 64, 127, 128, 255] {
        digest(&["origin.例", &"a".repeat(n)]);
    }
    for _ in 0..24 {
        let s: String = (0..next(&mut seed) % 150)
            .map(|_| char::from_u32(next(&mut seed) % 0xd800).unwrap())
            .collect();
        digest(&[&s]);
    }
}
mod origin_vectors;
mod source_vectors;
mod extra;
fn main() {
    extra::run();
    basics();
    ports::cases();
    ports::extra();
    source_vectors::cases();
    source_vectors::numbers();
    origin_vectors::run();
    private::run();
    ordered_vectors::run();
    apart::cases();
    apart_vectors::run();
    apart_vectors::layouts();
    messages::run();
    FILE.with_borrow_mut(|f| f.flush().unwrap());
}

mod apart_vectors;
mod messages;
mod ordered_vectors;
mod apart {
    use exact_collection_api::{field_key, Collection, Descriptor, Scalar, APART};
    use exact_store_api::{Batch, Operation};
    fn field_puts<'a>(batch: &'a Batch, prefix: &[u8]) -> Vec<(&'a [u8], &'a [u8])> {
        batch
            .entries()
            .filter(|(k, _)| k.starts_with(prefix) && k.get(6) == Some(&6))
            .filter_map(|(k, v)| Some((k, v?)))
            .collect()
    }
    include!(concat!(env!("S"), "/apart.rs"));
}

#[allow(dead_code, unused_imports)]
mod private {
    use crate::{Field, Holding, Projection, Scalar, Value};
    include!(concat!(env!("S"), "/private.rs"));
}

trait ObservedSchema {
    fn observed_schema(&self) -> Result<(), DescriptorError>;
}
impl ObservedSchema for Descriptor<'_> {
    fn observed_schema(&self) -> Result<(), DescriptorError> {
        schema(self, false)
    }
}
trait ObservedPage {
    fn observed_page(&self, d: &Descriptor) -> Result<(), Invalid>;
}
impl ObservedPage for Delta {
    fn observed_page(&self, d: &Descriptor) -> Result<(), Invalid> {
        let r = self.validate(d);
        let b = [vec![1, Delta::TAG], wire(self)].concat();
        invalid(57, &[spec(d), b].concat(), r.map(|_| vec![]));
        r
    }
}
fn encode<T: Record>(d: &Descriptor, v: &T) -> Result<Vec<u8>, Invalid> {
    let r = api::encode(d, v);
    let mut b = vec![1, T::TAG];
    if v.write(&mut b).is_ok() {
        invalid(58, &[spec(d), b].concat(), r.clone())
    }
    r
}
fn decode_structure<T: Record>(b: &[u8]) -> Result<T, Invalid> {
    let r = api::decode_structure::<T>(b);
    source_vectors::pause(|| {
        invalid(
            59,
            b,
            r.as_ref()
                .map(|v| [vec![1, T::TAG], wire(v)].concat())
                .map_err(|e| *e),
        )
    });
    r
}
fn position(d: &Descriptor, row: &Row, prefix: &[Value], pos: &Position) {
    let c = &d.collections[0];
    let x = [spec(d), wire(row), wire(&prefix.to_vec())].concat();
    let mut y = wire(pos);
    for b in [
        c.prefix_key(prefix),
        c.position_key(pos),
        c.cut_key(prefix, &Cut::Low),
        c.cut_key(prefix, &Cut::Before(pos.clone())),
        c.cut_key(prefix, &Cut::After(pos.clone())),
        c.cut_key(prefix, &Cut::High),
    ] {
        y.extend(wire(&b.unwrap()));
    }
    emit(60, &x, 0, &y);
}
