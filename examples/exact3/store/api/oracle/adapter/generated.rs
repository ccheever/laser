use candidate::StoreRead as _;
use exact_store_api as original;
use original::StoreRead as _;
use std::ops::Bound;

struct Defaults;
macro_rules! defaults {
    ($m:ident) => {
        impl $m::Store for Defaults {
            fn get(&self, _: &[u8]) -> Result<Option<Vec<u8>>, $m::Refusal> {
                unreachable!()
            }
            fn get_many(&self, _: &[&[u8]]) -> Result<Vec<Option<Vec<u8>>>, $m::Refusal> {
                unreachable!()
            }
            fn range(
                &self,
                _: $m::Range<'_>,
                _: &mut dyn FnMut(&[u8], &[u8]) -> bool,
            ) -> Result<(), $m::Refusal> {
                unreachable!()
            }
            fn commit(&mut self, _: &$m::Batch, _: $m::Durability) -> Result<(), $m::Refusal> {
                unreachable!()
            }
            fn maintain(&mut self) -> Result<bool, $m::Refusal> {
                unreachable!()
            }
            fn space(&self) -> Result<$m::Space, $m::Refusal> {
                unreachable!()
            }
        }
    };
}
defaults!(original);
defaults!(candidate);
macro_rules! batch {
    ($m:ident) => {{
        use $m::Operation::*;
        $m::Batch::new([Put(b"k".to_vec(), b"v".to_vec()), Delete(b"d".to_vec())])
    }};
}
fn key(rng: &mut Generator) -> Vec<u8> {
    let mut v = vec![rng.next() as u8; rng.pick(&[0, 1, 2, 12, 13, 14, 1023, 1024, 1025])];
    if rng.next() % 2 == 0 {
        let n = v.len().min(original::RESERVED_PREFIX.len());
        v[..n].copy_from_slice(&original::RESERVED_PREFIX[..n]);
        if n > 0 && rng.next() % 2 == 0 {
            v[rng.next() % n] ^= 1;
        }
    }
    v
}
fn main() {
    probe!(
        laser_sapi_check,
        original::validate_key(b"k").is_ok(),
        candidate::validate_key(b"k").is_ok()
    );
    probe!(
        laser_sapi_default_durable,
        original::Store::opened_durable(&Defaults),
        candidate::Store::opened_durable(&Defaults)
    );
    probe!(
        laser_sapi_plan,
        format!("{:?}", batch!(original)),
        format!("{:?}", batch!(candidate))
    );
    probe!(
        laser_sapi_add,
        format!("{:?}", batch!(original)),
        format!("{:?}", batch!(candidate))
    );
    let a = batch!(original).unwrap();
    let b = batch!(candidate).unwrap();
    probe!(
        laser_sapi_offsets,
        format!("{a:?} {a:#?} {a:x?} {a:X?}"),
        format!("{b:?} {b:#?} {b:x?} {b:X?}")
    );
    probe!(
        laser_sapi_offsets,
        format!("{:?} {a:?}", original::Batch::default()),
        format!("{:?} {b:?}", candidate::Batch::default())
    );
    probe!(
        laser_sapi_empty,
        format!("{:?}", original::EmptyStore.read(b"key")),
        format!("{:?}", candidate::EmptyStore.read(b"key"))
    );
    probe!(
        laser_sapi_empty,
        format!("{:?}", original::EmptyStore.read_many(&[b"key"])),
        format!("{:?}", candidate::EmptyStore.read_many(&[b"key"]))
    );
    probe!(
        laser_sapi_format,
        original::Refusal::Busy.to_string(),
        candidate::Refusal::Busy.to_string()
    );
    probe!(
        laser_sapi_format,
        original::StoreKind::Sqlite.to_string(),
        candidate::StoreKind::Sqlite.to_string()
    );

    let large = "x".repeat(65535) + "界" + &"a".repeat(65536);

    let mut keys = vec![b"key".as_slice(); 513];
    keys[256] = &[0];
    for (index, key) in [
        (512, b"z".as_slice()),
        (256, large.as_bytes()),
        (255, b"\0exact-store\0"),
        (1, b""),
    ] {
        keys[index] = key;

        assert_eq!(
            format!("{:?}", original::EmptyStore.read_many(&keys)),
            format!("{:?}", candidate::EmptyStore.read_many(&keys))
        );
    }
    assert_eq!(
        original::Refusal::HostFailure(large.clone()).to_string(),
        candidate::Refusal::HostFailure(large).to_string()
    );
    let mut rng = Generator(0x4267);
    let mut count = 0;
    for i in 0..1_000_000 {
        let k = key(&mut rng);
        let other = key(&mut rng);
        let x = &k[..];
        let y = if i % 4 == 0 { x } else { &other[..] };
        let lo = rng.pick(&[Bound::Unbounded, Bound::Included(x), Bound::Excluded(x)]);
        let hi = rng.pick(&[Bound::Unbounded, Bound::Included(y), Bound::Excluded(y)]);
        let limit = rng.pick(&[0, 1, usize::MAX, u32::MAX as usize + 1]);
        let reverse = rng.next() % 2 == 0;
        let a = original::Range {
            lo,
            hi,
            limit,
            reverse,
        };
        let b = candidate::Range {
            lo,
            hi,
            limit,
            reverse,
        };
        if i == 0 {
            probe!(
                laser_sapi_bounds,
                a.has_entries().is_ok(),
                b.has_entries().is_ok()
            );
            probe!(
                laser_sapi_bounds,
                original::EmptyStore.visit(a, &mut |_, _| true).is_ok(),
                candidate::EmptyStore.visit(b, &mut |_, _| true).is_ok()
            );
        }
        macro_rules! results {
            ($m:ident,$range:ident) => {{
                let keys = [x, y];
                let store = $m::EmptyStore;
                format!(
                    "{:?} {:?} {:?} {:?} {:?}",
                    $m::validate_key(x),
                    store.read(x),
                    store.read_many(&keys[..i % 3]),
                    $range.has_entries(),
                    store.visit($range, &mut |_, _| true)
                )
            }};
        }
        assert_eq!(
            results!(original, a),
            results!(candidate, b),
            "case {i} {k:?} {other:?} {a:?}"
        );
        let msg = format!("{}\0\r\n界\u{10ffff}", rng.next());
        assert_eq!(
            original::Refusal::CannotRecover(msg.clone()).to_string(),
            candidate::Refusal::CannotRecover(msg.clone()).to_string(),
            "case {i} {msg:?}"
        );
        count += 1;
    }
    for label in [
        "validate_key",
        "read",
        "read_many",
        "range",
        "visit",
        "refusal_display",
    ] {
        println!("generated {label} {count}");
    }
    if std::env::var("mode").as_deref() == Ok("bench") {
        let left = original::EmptyStore;
        let right = candidate::EmptyStore;
        let key = [42; 1024];
        let mut keys = vec![key.as_slice(); 4_180_000];
        let packed = keys.len() * (4 + key.len());
        assert!(packed > u32::MAX as usize);
        assert!(left.read_many(&keys).unwrap() == right.read_many(&keys).unwrap());
        *keys.last_mut().unwrap() = b"";
        assert_eq!(
            format!("{:?}", left.read_many(&keys).unwrap_err()),
            format!("{:?}", right.read_many(&keys).unwrap_err())
        );
        println!("wide key_bytes {packed}");
    }
}
