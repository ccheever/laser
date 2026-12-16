// The driver prepends the original GROUPS and word definitions and
// links the exact same native library that receives the stock tests.
#[allow(dead_code)]
#[path = "abi/anatomy.rs"]
mod k;

fn check_words() -> usize {
    let mut seed = 0x1139_0002u32;
    let mut bytes = Vec::new();
    let mut count = 0;
    for i in 0..1_000_000usize {
        bytes.clear();
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 16
        };
        match i % 16 {
            0 => bytes.extend_from_slice(GROUPS[i / 16 % GROUPS.len()].as_bytes()),
            1 => bytes.extend_from_slice(&[b'a', (i / 16) as u8, b'-']),
            2 => bytes.extend_from_slice(&['é' as u8, 0, b'\n']),
            3 => bytes.extend_from_slice("aü–π".as_bytes()),
            4 if i < 256 => bytes.resize(u16::MAX as usize, b'a'),
            _ => {
                let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789-";
                let size = next() % 64;
                for _ in 0..size {
                    bytes.push(alphabet[next() as usize % alphabet.len()]);
                }
                if i % 3 == 0 {
                    bytes.push(next() as u8);
                }
            }
        }
        let text = std::str::from_utf8(&bytes).ok();
        let want_word = text.is_some_and(word);
        let want_group = text.and_then(|s| GROUPS.iter().position(|g| *g == s))
            .map_or(0, |j| 1u32 << j);
        let got_word = k::cl_anatomy_word(&bytes);
        let got_group = k::cl_anatomy_group(&bytes);
        assert_eq!(got_word, Ok(want_word), "word input {i}: {bytes:?}");
        assert_eq!(got_group, Ok(want_group), "group input {i}: {bytes:?}");
        count += 1;
    }
    count
}

fn check_storage() -> usize {
    let absent = u32::MAX;
    let depth = 4096;
    let mut data = Vec::new();
    for i in 0..depth {
        data.extend([if i == 0 { absent } else { i-1 }, 6, 0, 0, 0]);
    }
    data.extend([depth-1, 1, absent-1, 0, 0]);
    let n = data.len()/5;
    let mut slots = vec![0; 4*n];
    let mut values = vec![0; n];
    let mut tree = vec![0; 4*n];
    let mut work = vec![0; 5*n];
    let mut dst = [0; 1];
    let mut checks = 0;
    let mut check = |result, want| {
        assert_eq!(result, Ok(want));
        checks += 1;
    };
    check(k::cl_anatomy_viewport(&data, &[], &[absent-1], &[], &mut slots, &mut values), 1);
    check(k::cl_anatomy_viewport(&data, &[], &[], &[], &mut slots, &mut values), 0);
    check(k::cl_anatomy_viewport(&data, &[], &[], &[1], &mut slots, &mut values), 5);
    check(k::cl_anatomy_reads(&data, &[], true, &[], &mut slots, &mut dst), 1);
    assert_eq!(dst[0], absent-1);
    check(k::cl_anatomy_reads(&data, &[], true, &[], &mut slots[..2*n-3], &mut dst), absent);
    check(k::cl_anatomy_leaves(&data, &[], u64::MAX, &mut slots, &mut tree, &mut work, &mut dst), 1);
    assert_eq!(dst[0], 0);
    check(k::cl_anatomy_leaves(&data, &[], 0, &mut slots, &mut tree[..4*n-1], &mut work, &mut dst), absent);
    check(k::cl_anatomy_leaves(&data, &[], 0, &mut slots, &mut tree, &mut work[..1], &mut dst), absent-1);
    for pos in [0, 3, 4] {
        let mut row = [absent, 1, 0, 0, 0];
        row[pos] = absent-1;
        check(k::cl_anatomy_reads(&row, &[], true, &[], &mut slots, &mut dst), absent);
    }
    let mut raw = [0];
    let mut kept = [0];
    let mut omitted = [0];
    for styles in [&[0,1], &[1,absent-1], &[2,1]] {
        check(k::cl_anatomy_slot_attrs(styles, &[1], &[0;4], &[], &mut raw,
                                      &mut kept, &mut omitted, &mut dst), absent);
    }
    check(k::cl_anatomy_slot_attrs(&[1,1], &[1], &[0,0,absent-1,2], &[], &mut raw,
                                  &mut kept, &mut omitted, &mut dst), absent);
    checks
}

fn main() {
    let storage = check_storage();
    let words = check_words();
    println!("{storage} {words}");
}
