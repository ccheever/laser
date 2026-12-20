//! @ref LLP 0049.017.014#carrying-a-vector-result
//! Check the private validation result before allowing an update.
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
    "b _laser_validate"
);
unsafe extern "C" {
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

fn probe(buf: &mut [u32], offset: usize, k: u32, stats: &mut [usize; 2]) {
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
        return;
    }
    let (keys, bins) = buf[offset..offset + n].split_at_mut(k as usize);
    // Vary the suffix between validation and use. Reuse the same extrema,
    // recompute each bin independently and force unsigned wraparound.
    for (j, bin) in bins.iter_mut().enumerate() {
        *bin = u32::MAX - (j % 3) as u32;
        let hits = keys.iter().filter(|&&x| x as usize == j).count();
        expected[offset + k as usize + j] = bin.wrapping_add(hits as u32);
    }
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

fn main() {
    let mut stats = [0usize; 2];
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
    println!(
        "{} validation records, {} successful split updates",
        stats[0], stats[1]
    );
}
