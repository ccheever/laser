// Access the test-only Strings::decode at the same visibility as its own
// tests. Compile the exact pinned file by path, using the unmodified
// exact_plan rlib's Reader, Writer and PlanError. Never install a shim.
extern crate alloc;
use bytes::{Reader, Writer};
use exact_plan::{bytes, PlanError};
use std::io::{BufWriter, Write};

#[allow(dead_code, unused_imports)]
mod pinned;

fn encoded(texts: &[&str]) -> Vec<u8> {
    let mut w = Writer::default();
    w.u32(texts.len() as u32);
    for text in texts {
        w.string(text);
    }
    w.u32(7);
    w.into_vec()
}

fn append(dst: &mut Vec<u8>, bytes: &[u8]) {
    dst.extend((bytes.len() as u32).to_le_bytes());
    dst.extend(bytes);
}

fn snapshot(dst: &mut Vec<u8>, strings: &pinned::Strings) {
    dst.extend((strings.len() as u32).to_le_bytes());
    for text in strings.iter() {
        append(dst, text.as_bytes());
    }
    append(dst, format!("{strings:?}").as_bytes());
}

fn pool(
    data: Vec<u8>,
    lent: bool,
    nonempty: bool,
    push: &str,
    id: u32,
    replacement: &str,
) -> Vec<u8> {
    let data: &'static [u8] = Box::leak(data.into_boxed_slice());
    let mut v = vec![lent as u8, nonempty as u8];
    append(&mut v, data);
    let mut r = Reader::new(data);
    let loan = lent.then_some(data);
    let decoded = if nonempty {
        pinned::Strings::decode_nonempty(&mut r, data, loan)
    } else {
        pinned::Strings::decode(&mut r, data, loan)
    };
    v.extend((r.position() as u32).to_le_bytes());
    let mut strings = match decoded {
        Ok(s) => s,
        Err(e) => {
            let (tag, x, y) = match e {
                PlanError::BadCount(n) => (10, n, 0),
                PlanError::BadUtf8 => (11, 0, 0),
                PlanError::Truncated { needed, available } => (1, needed as u32, available as u32),
                _ => panic!("{e:?}"),
            };
            v.push(tag);
            v.extend(x.to_le_bytes());
            v.extend(y.to_le_bytes());
            return v;
        }
    };
    v.push(0);
    snapshot(&mut v, &strings);
    for text in strings.iter() {
        if !text.is_empty() {
            assert_eq!(data.as_ptr_range().contains(&text.as_ptr()), lent);
        }
    }
    assert!(strings.get(strings.len()).is_none());
    let mut built = pinned::Strings::default();
    built.extend(strings.iter().map(str::to_owned));
    assert_eq!(strings, built);
    let old = strings.identity();
    append(&mut v, push.as_bytes());
    strings.push(push);
    assert_ne!(strings, built);
    if !built.is_empty() {
        assert_eq!(strings.identity(), old);
    }
    snapshot(&mut v, &strings);
    let id = (id as usize) % strings.len();
    v.extend((id as u32).to_le_bytes());
    append(&mut v, replacement.as_bytes());
    let clone = strings.clone();
    strings.set(id, replacement);
    snapshot(&mut v, &strings);
    v.push((clone == strings) as u8);
    v
}

fn writer(bits: u64, text: &str, raw: &[u8]) -> Vec<u8> {
    let mut v = bits.to_le_bytes().to_vec();
    append(&mut v, text.as_bytes());
    append(&mut v, raw);
    let mut w = Writer::default();
    assert!(w.is_empty());
    w.u8(bits as u8);
    w.u16(bits as u16);
    w.u32(bits as u32);
    w.i32(bits as i32);
    w.u64(bits);
    w.f64(f64::from_bits(bits));
    w.string(text);
    w.bytes(raw);
    assert_eq!(w.len(), w.clone().into_vec().len());
    append(&mut v, &w.into_vec());
    v
}

fn save(name: &str, cases: &[Vec<u8>]) {
    let mut file = BufWriter::new(std::fs::File::create(format!("{name}.bin")).unwrap());
    for case in cases {
        file.write_all(&(case.len() as u32).to_le_bytes()).unwrap();
        file.write_all(case).unwrap();
    }
    println!("{name}: {} vectors", cases.len());
}

fn main() {
    // All four embedded pool.rs tests, including their literal operation inputs.
    let sample = encoded(&["", "a", "héllo", "b"]);
    let mut pools = vec![
        pool(sample.clone(), false, false, "after", 1, "A"),
        pool(encoded(&["x", "yz"]), true, false, "", 1, "zz"),
        pool(
            vec![1, 0, 0, 0, 2, 0, 0, 0, 255, 254],
            false,
            false,
            "",
            0,
            "",
        ),
        pool(encoded(&["p", "q"]), false, false, "r", 1, "q"),
    ];
    for lent in [false, true] {
        pools.push(pool(
            encoded(&["a\u{301}", "\u{7f}\u{9f}", "\u{200d}", "\u{10ffff}"]),
            lent,
            true,
            "\u{fe0f}",
            2,
            "\u{8}",
        ));
        for end in 0..=sample.len() {
            pools.push(pool(sample[..end].to_vec(), lent, true, "added", 3, "new"));
        }
        for nonempty in [false, true] {
            pools.push(pool(encoded(&[]), lent, nonempty, "x", 0, ""));
        }
        pools.push(pool(encoded(&["", "q", "q", ""]), lent, true, "q", 0, "q"));
        pools.push(pool(
            encoded(&["a\0\n\t\"\\", "日📬"]),
            lent,
            false,
            "",
            2,
            "b",
        ));
    }
    let mut writers = Vec::new();
    for bits in [
        0,
        1,
        u64::MAX,
        1 << 63,
        0x7ff0000000000001,
        0xfff88123456789ab,
    ] {
        writers.push(writer(bits, "héllo", &[0, 255, 128]));
    }
    for n in [0, 1, 1023, 1024, 1025, 2048, 4097] {
        writers.push(writer(0x8070605040302010, &"a".repeat(n), &vec![98; n]));
    }
    let mut seed = 0x39ad102b56f6c2a1u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let alphabet = [
        "", "a", "héllo", "日", "📬", "b\n", "\0", "\t", " ", "\r", "\"", "\\", "é",
    ];
    for _ in 0..256 {
        let n = next() as usize % 11;
        let mut pick = || alphabet[(next() >> 32) as usize % alphabet.len()];
        let texts: Vec<_> = (0..n).map(|_| pick()).collect();
        let push = pick();
        let replacement = pick();
        let bits = next();
        pools.push(pool(
            encoded(&texts),
            bits & 2 != 0,
            false,
            push,
            bits as u32,
            replacement,
        ));
        writers.push(writer(bits, &texts.concat(), &bits.to_be_bytes()));
    }
    save("pool", &pools);
    save("write", &writers);
}
