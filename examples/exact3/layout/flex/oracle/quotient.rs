// Same checked input domain and quotient decomposition as K.
pub fn matched(free: i64, index: u32, count: u32, reverse: bool) -> i64 {
    assert!(index <= count && count != 0);
    let i = u64::from(if reverse { count - index } else { index });
    let d = u64::from(count);
    let n = free.unsigned_abs();
    let p = n % d * i;
    let q = n / d * i + p / d;
    let below = p % d < d - (d >> 1);
    let v = if free < 0 {
        (q.saturating_sub(below as u64) as i64).wrapping_neg()
    } else {
        (q + u64::from(!below)) as i64
    };
    if reverse {
        free - v
    } else {
        v
    }
}

pub fn matched_before(pack: u32, i: u32, n: u32, f: i64) -> i64 {
    assert!(i < n);
    let rev = pack & 8 != 0;
    let rule = pack & 7;
    match rule {
        0 => 0,
        1 => f,
        2 => {
            if rev {
                f - f / 2
            } else {
                f / 2
            }
        }
        3 if n == 1 => 0,
        _ if f <= 0 => {
            if rev && rule != 3 {
                f
            } else {
                0
            }
        }
        _ => {
            let at = if rev { n - 1 - i } else { i };
            let count = n as u64;
            let (buckets, start) = match rule {
                3 => (count - 1, 0),
                4 => (count, f as u64 / (2 * count)),
                _ => (count + 1, f as u64 / (count + 1)),
            };
            let x = f as u64;
            let p = x % buckets * at as u64;
            let q = x / buckets * at as u64 + p / buckets;
            let offset = (start + q + u64::from(p % buckets >= buckets - buckets / 2)) as i64;
            if rev {
                f - offset
            } else {
                offset
            }
        }
    }
}
