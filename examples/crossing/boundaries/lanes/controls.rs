#[inline(always)]
fn halves(r: &Row) -> [uint8x16_t; 2] {
    // The two unaligned 16-byte loads stay within the four words.
    unsafe { [0, 2].map(|i| vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(r.as_ptr().add(i))))) }
}

fn split<const TWO: bool>(rows: &[Row]) -> u64 {
    let mut sum = 0;
    // At most 31 contributions of at most 8 to each lane.
    unsafe {
        for part in rows.chunks(if TWO { 62 } else { 31 }) {
            let mut a = vdupq_n_u8(0);
            let mut b = a;
            let mut c = a;
            let mut d = a;
            let mut pairs = part.chunks_exact(if TWO { 2 } else { 1 });
            for pair in &mut pairs {
                let [x, y] = halves(&pair[0]);
                a = vaddq_u8(a, x);
                b = vaddq_u8(b, y);
                if TWO {
                    let [x, y] = halves(&pair[1]);
                    c = vaddq_u8(c, x);
                    d = vaddq_u8(d, y);
                }
            }
            if let Some(r) = pairs.remainder().first() {
                let [x, y] = halves(r);
                a = vaddq_u8(a, x);
                b = vaddq_u8(b, y);
            }
            sum += u64::from(vaddlvq_u8(a)) + u64::from(vaddlvq_u8(b));
            if TWO {
                sum += u64::from(vaddlvq_u8(c)) + u64::from(vaddlvq_u8(d));
            }
        }
    }
    sum
}

fn pair30(rows: &[Row]) -> u64 {
    let mut sum = 0;
    let (pairs, tail) = rows.as_chunks::<2>();
    // Fifteen pairs add at most 240 to a byte. Drain an odd row alone.
    unsafe {
        for part in pairs.chunks(15) {
            let mut a = vdupq_n_u8(0);
            let mut b = a;
            for pair in part {
                let [x, y] = halves(&pair[0]);
                let [z, w] = halves(&pair[1]);
                a = vaddq_u8(a, vaddq_u8(x, z));
                b = vaddq_u8(b, vaddq_u8(y, w));
            }
            sum += u64::from(vaddlvq_u8(a)) + u64::from(vaddlvq_u8(b));
        }
        if let Some(row) = tail.first() {
            let [a, b] = halves(row);
            sum += u64::from(vaddlvq_u8(a)) + u64::from(vaddlvq_u8(b));
        }
    }
    sum
}
