// Compare the linked K ABI on deterministic grammars, including the
// result bytes and the first failing input. The journal pairs are from
// the unmodified evaluator in the Rust test workspace.
include!("state_k.rs");
use std::io::{BufReader, Read};
const N: usize = 1_000_000;
const BAD: u32 = u32::MAX;
const SPACE: u32 = BAD - 2;
fn random(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
fn names(s: &mut u64) -> usize {
    let mut raw = String::new();
    let mut dst = vec![0; 512];
    let mut done = 0;
    let special = [
        '\0',
        '\r',
        '\n',
        '\t',
        '"',
        '\\',
        '\u{7f}',
        '\u{200b}',
        '\u{2028}',
        '\u{10ffff}',
        '\u{301}',
        '\u{feff}',
        '\u{e000}',
    ];
    for i in 0..N {
        raw.clear();
        for _ in 0..(random(s) % 16) {
            let n = random(s);
            raw.push(match n % 5 {
                0 => special[(n as usize >> 8) % special.len()],
                1 => char::from((n >> 8) as u8 % 32),
                2 => char::from_u32(0x300 + (n >> 8) as u32 % 112).unwrap(),
                _ => char::from_u32((n >> 8) as u32 % 0x110000).unwrap_or('🦀'),
            });
        }
        let expected = format!("NonFiniteValue {{ name: {raw:?} }}");
        let write = |buf: &mut [u8]| {
            ce_action_refusal_message(
                6,
                false,
                false,
                false,
                &[],
                raw.as_bytes(),
                &[],
                &[],
                0,
                0,
                buf,
            )
            .unwrap()
        };
        let size = write(&mut dst);
        assert_eq!(size as usize, expected.len(), "Debug {i}: {raw:?}");
        assert_eq!(
            &dst[..size as usize],
            expected.as_bytes(),
            "Debug {i}: {raw:?}"
        );
        if i % 128 == 0 {
            assert_eq!(
                write(&mut dst[..expected.len() - 1]),
                SPACE,
                "short Debug {i}: {raw:?}"
            );
        }
        done += 1;
    }
    for bad in [
        &[0xff][..],
        &[0xc0, 0x80],
        &[0xed, 0xa0, 0x80],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xe2, 0x82],
    ] {
        assert!(std::str::from_utf8(bad).is_err());
        assert_eq!(
            ce_action_refusal_message(6, false, false, false, &[], bad, &[], &[], 0, 0, &mut dst)
                .unwrap(),
            BAD
        );
    }
    done
}
fn visits(s: &mut u64) -> usize {
    let mut done = 0;
    for i in 0..N {
        let n = random(s);
        let mut key = match i % 6 {
            0 => n.to_string(),
            1 => format!("+{:024}", n),
            2 => format!("{}", u64::MAX as u128 + (n % 17) as u128 - 8),
            _ => (0..(n % 26))
                .map(|_| char::from(b'0' + (random(s) % 10) as u8))
                .collect(),
        };
        if i % 6 == 4 || i % 6 == 5 {
            let at = (n as usize >> 8) % (key.len() + 1);
            key.insert(
                at,
                ['+', '-', ' ', '_', 'a', '.', '٣', '\r', '\0'][(n as usize >> 16) % 9],
            );
        }
        let parse = key.parse::<u64>().ok();
        let value = parse.unwrap_or(n);
        let check =
            |id| ce_is_active_modal_slot(false, 0, &[], key.as_bytes(), &[id, 1, 0], 3).unwrap();
        assert_eq!(check(value), parse.is_some(), "key {i}: {key:?}");
        assert!(!check(value.wrapping_add(1)), "adjacent id {i}: {key:?}");
        done += 1;
    }
    done
}
fn blob(file: &mut impl Read, bytes: &mut Vec<u8>) {
    let mut n = [0; 4];
    file.read_exact(&mut n).unwrap();
    bytes.resize(u32::from_le_bytes(n) as usize, 0);
    file.read_exact(bytes).unwrap();
}
fn journal(path: String) -> usize {
    let mut file = BufReader::new(std::fs::File::open(path).unwrap());
    let (mut encoded, mut expected, mut input, mut dst) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut done = 0;
    for i in 0..N {
        blob(&mut file, &mut encoded);
        blob(&mut file, &mut expected);
        let name = b"slot";
        dst.resize(name.len() + expected.len(), 0);
        let size = ce_write(name, &encoded, &mut dst).unwrap();
        assert_eq!(size as usize, dst.len(), "write {i}: {encoded:?}");
        assert_eq!(&dst[..name.len()], name);
        assert_eq!(&dst[name.len()..], &expected, "write {i}: {encoded:?}");
        input.clear();
        input.extend(name);
        input.extend(&encoded);
        let mut rows = [BAD; 4];
        dst.fill(0);
        let count = ce_state_write_batch(
            &input,
            &[name.len() as u32, input.len() as u32],
            &mut dst,
            &mut rows,
        )
        .unwrap();
        assert_eq!(count, 1, "batch {i}: {encoded:?}");
        assert_eq!(
            rows,
            [0, name.len() as u32, size, 0],
            "batch offsets {i}: {encoded:?}"
        );
        assert_eq!(&dst[..name.len()], name);
        assert_eq!(&dst[name.len()..], &expected, "batch {i}: {encoded:?}");
        if i % 128 == 0 {
            assert_eq!(
                ce_write(name, &encoded, &mut dst[..size as usize - 1]).unwrap(),
                SPACE,
                "short write {i}: {encoded:?}"
            );
        }
        done += 1;
    }
    assert_eq!(file.read(&mut [0]).unwrap(), 0);
    for tag in 0..=255u8 {
        let status = ce_write(&[], &[tag], &mut [0; 4]).unwrap();
        assert_eq!(
            status,
            if matches!(tag, 3 | 4) { 4 } else { BAD },
            "lone tag {tag}"
        );
    }
    done
}
fn main() {
    let mut seed = 0xa55accee52341676;
    println!("debug {}", names(&mut seed));
    println!("visits {}", visits(&mut seed));
    if let Some(path) = std::env::args().nth(1) {
        println!("journal {}", journal(path));
    }
}
