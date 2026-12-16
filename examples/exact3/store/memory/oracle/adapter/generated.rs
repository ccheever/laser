use exact_store_api::*;
use exact_store_memory as original;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

fn main() {
    let a = original::Directories::default().with_opened_durable(true);
    let b = candidate::Directories::default().with_opened_durable(true);
    let p = Path::new("dir");
    probe!(
        laser_sm_plan,
        a.open_next(p).map(|(_, n)| n),
        b.open_next(p).map(|(_, n)| n)
    );
    probe!(
        laser_sm_call,
        a.open_next(p).map(|(_, n)| n),
        b.open_next(p).map(|(_, n)| n)
    );
    probe!(
        laser_sm_call,
        a.open_next_when(p, &mut |_| OpenDecision::Accept)
            .map(|v| v.map(|(_, n)| n)),
        b.open_next_when(p, &mut |_| OpenDecision::Accept)
            .map(|v| v.map(|(_, n)| n))
    );
    let mut x = a.open(p, 3).unwrap();
    let mut y = b.open(p, 3).unwrap();
    probe!(laser_sm_call, x.opened_durable(), y.opened_durable());
    let batch = Batch::new([Operation::Put(vec![0], vec![42])]).unwrap();
    probe!(
        laser_sm_call,
        x.commit(&batch, Durability::Strict),
        y.commit(&batch, Durability::Strict)
    );
    probe!(laser_sm_call, x.get(&[0]), y.get(&[0]));
    probe!(laser_sm_call, x.get_many(&[&[0]]), y.get_many(&[&[0]]));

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

        assert_eq!(x.get_many(&keys), y.get_many(&keys));
    }
    assert_eq!(x.get(large.as_bytes()), y.get(large.as_bytes()));
    let range = Range {
        lo: Bound::Unbounded,
        hi: Bound::Unbounded,
        limit: 1,
        reverse: false,
    };
    probe!(
        laser_sm_call,
        x.range(range, &mut |_, _| true),
        y.range(range, &mut |_, _| true)
    );
    probe!(laser_sm_call, x.space(), y.space());
    probe!(laser_sm_call, x.maintain(), y.maintain());
    probe!(laser_sm_call, a.close(x), b.close(y));
    probe!(laser_sm_call, a.destroy(p), b.destroy(p));
    let mut rng = Generator(0x27bc);
    let mut count = 0;
    for i in 0..1_000_000 {
        // Vary the spelling of a bounded set of live directory identities.
        let mut bytes = Vec::new();
        for _ in 0..rng.next() % 4 {
            if !bytes.is_empty() {
                bytes.extend(rng.pick(&[b"/".as_slice(), b"//", b"/./"]));
            }
            bytes.extend(rng.pick(&[
                b"".as_slice(),
                b"/",
                b".",
                b"..",
                b"a",
                b"b",
                b"\x00",
                b"\xff",
                "é".as_bytes(),
            ]));
        }
        let p = Path::new(OsStr::from_bytes(&bytes));
        assert_eq!(
            a.open_next(p).map(|(_, n)| n),
            b.open_next(p).map(|(_, n)| n),
            "case {i} {bytes:?}"
        );
        if rng.next() % 9 == 0 {
            assert_eq!(a.destroy(p), b.destroy(p), "destroy {i} {bytes:?}");
        }
        count += 1;
    }
    println!("generated path_identity {count}");
    if std::env::var("mode").as_deref() == Ok("bench") {
        let left = a.open(p, 1).unwrap();
        let right = b.open(p, 1).unwrap();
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
