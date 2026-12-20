//! @ref LLP 0049.017.014#carrying-a-vector-result
//! @ref LLP 0049.017.014#grouped-updates
//! Compare the public entry and the private split against Rust counts.
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct ResultSlot {
    error: u64,
    lo: u32,
    hi: u32,
}
#[repr(C)]
struct Read {
    p: *const u32,
    n: u32,
}
#[repr(C)]
struct Edit {
    p: *mut u32,
    n: u32,
}
core::arch::global_asm!(
    ".text",
    ".p2align 2",
    "_extra_bits:",
    "movk x1, #0x4abc, lsl #48",
    "movk x2, #0xffff, lsl #32",
    "b _laser_validate",
    "_extra_public:",
    "movk x1, #0x7aaa, lsl #32",
    "movk x2, #0xcccc, lsl #48",
    "b _laser_outlined",
    "_extra_update:",
    "movk x1, #0xfffe, lsl #32",
    "movk x3, #0x1234, lsl #48",
    "movk x4, #0x4000, lsl #32",
    "movk x5, #0x8000, lsl #48",
    "b _laser_update"
);
unsafe extern "C" {
    fn required_calls(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn assumed(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn ordinary(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn matched(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn tuned(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn extra_public(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn extra_update(keys: Read, bins: Edit, lo: u32, hi: u32, out: *mut u64) -> u32;
    fn laser_outlined(packet: Edit, k: u32, out: *mut u64) -> u32;
    fn extra_bits(data: Read, k: u32, out: *mut ResultSlot) -> u32;
    fn laser_update(keys: Read, bins: Edit, lo: u32, hi: u32, out: *mut u64) -> u32;
}
fn oracle(input: &[u32], k: u32) -> ResultSlot {
    let none = ResultSlot {
        error: 0,
        lo: 0,
        hi: 0,
    };
    let Some((keys, bins)) = input.split_at_checked(k as usize) else {
        return ResultSlot {
            error: 1 << 32,
            ..none
        };
    };
    if let Some(bad) = keys.iter().position(|&x| x as usize >= bins.len()) {
        return ResultSlot {
            error: (2 << 32) | bad as u64,
            ..none
        };
    }
    if k < 64 {
        return none;
    }
    ResultSlot {
        error: 0,
        lo: *keys.iter().min().unwrap(),
        hi: *keys.iter().max().unwrap(),
    }
}

fn probe(buf: &mut [u32], offset: usize, k: u32, stats: &mut [usize; 7]) {
    let n = buf.len() - offset - 1;
    let mut expected = buf.to_vec();
    let words = &mut buf[offset..offset + n];
    let want = oracle(words, k);
    let mut out = ResultSlot {
        error: u64::MAX,
        lo: u32::MAX,
        hi: u32::MAX,
    };
    let packet = Read {
        p: words.as_ptr(),
        n: n as u32,
    };
    // A live initialized read-only packet and separate aligned result.
    assert_eq!(unsafe { extra_bits(packet, k, &mut out) }, 0);
    assert_eq!(out, want, "k={k}, n={n}");
    assert_eq!(buf, expected);
    stats[0] += 1;
    if out.error != 0 {
        public(buf, offset, n, k, want.error, &expected);
        return;
    }
    stats[match (k, want.hi - want.lo) {
        (0, _) if n == 0 => 6,
        (0..=7, _) => 2,
        (64.., 0) => 4,
        (64.., 1..=3) => 5,
        _ => 3,
    }] += 1;
    let (keys, bins) = buf[offset..offset + n].split_at_mut(k as usize);
    // Vary the suffix between validation and use. Reuse the same extrema,
    // recompute each bin independently and force unsigned wraparound.
    for (j, bin) in bins.iter_mut().enumerate() {
        *bin = u32::MAX - (j % 3) as u32;
        let hits = keys.iter().filter(|&&x| x as usize == j).count();
        expected[offset + k as usize + j] = bin.wrapping_add(hits as u32);
    }
    let mut original = expected.clone();
    original[offset + k as usize..offset + n].copy_from_slice(bins);
    let mut extra = original.clone();
    public(&mut original, offset, n, k, 0, &expected);
    let (prefix, suffix) = extra[offset..offset + n].split_at_mut(k as usize);
    let mut result = u64::MAX;
    // Same split contents in a second live packet, with nonzero
    // upper argument bits. All indices were validated on these keys.
    let copied = Edit {
        p: suffix.as_mut_ptr(),
        n: suffix.len() as u32,
    };
    let input = Read {
        p: prefix.as_ptr(),
        n: k,
    };
    assert_eq!(
        unsafe { extra_update(input, copied, out.lo, out.hi, &mut result) },
        0
    );
    assert_eq!(result, 0);
    assert_eq!(extra, expected);
    let left = Read {
        p: keys.as_ptr(),
        n: k,
    };
    let right = Edit {
        p: bins.as_mut_ptr(),
        n: bins.len() as u32,
    };
    let mut result = u64::MAX;
    // Successful check of this exact split, no intervening key changes.
    assert_eq!(
        unsafe { laser_update(left, right, out.lo, out.hi, &mut result) },
        0
    );
    assert_eq!(result, 0);
    assert_eq!(buf, expected);
    stats[1] += 1;
}

fn public(buf: &mut [u32], offset: usize, n: usize, k: u32, error: u64, expected: &[u32]) {
    type Entry = unsafe extern "C" fn(Edit, u32, *mut u64) -> u32;
    let entries: [(&str, Entry); 6] = [
        ("ordinary", ordinary),
        ("matched", matched),
        ("assumed", assumed),
        ("tuned", tuned),
        ("required_calls", required_calls),
        ("K upper bits", extra_public),
    ];
    for (name, run) in entries {
        let mut other = buf.to_vec();
        let mut result = u64::MAX;
        let packet = Edit {
            p: other[offset..offset + n].as_mut_ptr(),
            n: n as u32,
        };
        // Same input, split and disjoint result contract as K below.
        assert_eq!(unsafe { run(packet, k, &mut result) }, 0);
        assert_eq!(result, error, "{name} k={k}, n={n}");
        assert_eq!(other, expected, "{name} k={k}, n={n}");
    }
    let mut result = u64::MAX;
    let packet = Edit {
        p: buf[offset..offset + n].as_mut_ptr(),
        n: n as u32,
    };
    // A live writable packet with separate initialized result storage.
    assert_eq!(unsafe { laser_outlined(packet, k, &mut result) }, 0);
    assert_eq!(result, error, "k={k}, n={n}");
    assert_eq!(buf, expected, "k={k}, n={n}");
}

fn main() {
    let mut stats = [0usize; 7];
    for k in (0..=385usize).chain([511, 512, 513, 1023, 1024, 1025, 4096]) {
        for bins in [0, 1, 2, 3, 4, 5, 19] {
            let offset = 1 + (k + bins) % 4;
            let mut buf = vec![0xfeedfaceu32; offset + k + bins + 1];
            probe(&mut buf, offset, u32::MAX, &mut stats);
            for span in [1, 2, 3, 4, 5, 19] {
                let span = span.min(bins).max(1);
                for (i, x) in buf[offset..offset + k].iter_mut().enumerate() {
                    *x = (bins.saturating_sub(span) + ((i * 31 + i / 7) % span)) as u32;
                }
                probe(&mut buf, offset, k as u32, &mut stats);
            }
            for j in 0..k {
                if k > 385 && ![0, 1, 2, 63, 64, 127, 128, 129, 255, 256, 257, k - 1].contains(&j) {
                    continue;
                }
                let saved = buf[offset + j];
                buf[offset + j] = bins as u32;
                let last = buf[offset + k - 1];
                if j + 1 < k {
                    buf[offset + k - 1] = u32::MAX;
                }
                probe(&mut buf, offset, k as u32, &mut stats);
                buf[offset + k - 1] = last;
                buf[offset + j] = saved;
            }
        }
    }
    // Independent extrema in the prefix, later blocks and scalar suffix.
    // With two errors choose the first one even when the second is larger.
    for k in [63, 64, 127, 128, 129, 255, 256, 257, 385] {
        let mut buf = vec![9u32; k + 19 + 2];
        buf[1 + k / 3] = 0;
        buf[k] = 18;
        probe(&mut buf, 1, k as u32, &mut stats);
        if k >= 256 {
            buf[1 + 128] = 0x80000000;
            buf[1 + 255] = u32::MAX;
            probe(&mut buf, 1, k as u32, &mut stats);
        }
    }
    // Reuse the same bin across every group boundary and into the
    // residual, while keeping max-min high enough for the grouped path.
    for k in [9, 15, 16, 17, 63, 64, 65, 127, 128, 129, 257, 4097] {
        let mut buf = vec![2u32; k + 9 + 2];
        buf[1] = 8;
        probe(&mut buf, 1, k as u32, &mut stats);
    }
    // Interior key extrema with spare bins on both sides and an
    // earlier error whose value exceeds the later error.
    for k in [64, 65, 127, 128, 129, 255, 256, 257, 4096] {
        for span in 0..=4 {
            let mut buf = vec![7u32; k + 19 + 2];
            buf[1 + k / 2] += span;
            probe(&mut buf, 1, k as u32, &mut stats);
            buf[1 + k / 2] = u32::MAX;
            buf[k] = 19;
            probe(&mut buf, 1, k as u32, &mut stats);
        }
    }
    // Byte-table widths and chunk boundaries in tuned Rust. Interior
    // extrema straddle the low-byte wrap for the wider spans.
    for k in [239, 240, 241, 257, 479, 480, 481, 4096] {
        for span in [1usize, 3, 8, 9, 10, 11, 12, 13, 14, 15] {
            let n = if k == 4096 { 1024 } else { 300 };
            let mut buf = vec![0xfeedfaceu32; k + n + 2];
            for i in 0..k {
                buf[i + 1] = (250 + (i % (span + 1))) as u32;
            }
            probe(&mut buf, 1, k as u32, &mut stats);
        }
    }
    type Entry = unsafe extern "C" fn(Edit, u32, *mut u64) -> u32;
    for run in [
        laser_outlined as Entry,
        extra_public,
        ordinary,
        matched,
        assumed,
        tuned,
        required_calls,
    ] {
        for k in [0, 1] {
            let mut out = u64::MAX;
            // Zero length permits a null packet. No cell can be read.
            let empty = Edit {
                p: std::ptr::null_mut(),
                n: 0,
            };
            assert_eq!(unsafe { run(empty, k, &mut out) }, 0);
            assert_eq!(out, (k as u64) << 32);
        }
    }
    println!("K and five Rust entries match the oracle, plus null empty inputs at cuts 0 and 1");
    assert_eq!(stats, [540174, 14300, 288, 3426, 3628, 6952, 6]);
    assert_eq!(stats[1], stats[2..].iter().sum());
    assert!(stats[2..].iter().all(|&c| c > 0));
    println!(
        "{} public comparisons, successful inputs by expected path: {} empty, {} short, {} grouped, {} uniform, {} narrow",
        stats[0], stats[6], stats[2], stats[3], stats[4], stats[5]
    );
    println!(
        "{} validation records, {} successful split updates",
        stats[0], stats[1]
    );
}
