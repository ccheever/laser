//! @ref LLP 0049.017.014#frozen-counter-trial
//! Post-review sensitivity control. The two Rust versions share one algorithm.
#[repr(C)]
pub struct View {
    ptr: *mut u32,
    len: u32,
}

fn validate(keys: &[u32], n: u32) -> Result<(u32, u32), usize> {
    if keys.len() < 64 {
        if let Some(i) = keys.iter().position(|&k| k >= n) {
            return Err(i);
        }
        return Ok((0, 0));
    }
    if keys[0] >= n {
        return Err(0);
    }
    if keys[1] >= n {
        return Err(1);
    }
    let (mut lo, mut hi) = (u32::MAX, 0);
    for (g, group) in keys.chunks_exact(128).enumerate() {
        let (mut min, mut max) = (u32::MAX, 0);
        for &k in group {
            min = min.min(k);
            max = max.max(k);
        }
        lo = lo.min(min);
        hi = hi.max(max);
        if hi >= n {
            if let Some(i) = group.iter().position(|&k| k >= n) {
                return Err(g * 128 + i);
            }
        }
    }
    for i in (keys.len() / 128) * 128..keys.len() {
        let k = keys[i];
        if k >= n {
            return Err(i);
        }
        lo = lo.min(k);
        hi = hi.max(k);
    }
    Ok((lo, hi))
}

#[inline(always)]
fn count<const TRUST: bool>(data: &mut [u32], k: usize) -> u64 {
    let Some((keys, bins)) = data.split_at_mut_checked(k) else {
        return 1 << 32;
    };
    let (lo, hi) = match validate(keys, bins.len() as u32) {
        Err(i) => return (2 << 32) | i as u64,
        Ok(bounds) => bounds,
    };
    if keys.len() >= 64 && (hi as usize) < bins.len() {
        if lo == hi {
            bins[hi as usize] = bins[hi as usize].wrapping_add(k as u32);
            return 0;
        }
        if hi.wrapping_sub(lo) <= 3 && lo < hi {
            let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
            for &key in keys.iter() {
                let val = key.wrapping_sub(lo);
                a = a.wrapping_add(val & 1);
                b = b.wrapping_add(val >> 1);
                c = c.wrapping_add(val & 1 & (val >> 1));
            }
            let mut add = |j: u32, v: u32| {
                bins[j as usize] = bins[j as usize].wrapping_add(v);
            };
            add(
                lo,
                (k as u32).wrapping_sub(a).wrapping_sub(b).wrapping_add(c),
            );
            if lo + 1 <= hi {
                add(lo + 1, a.wrapping_sub(c));
            }
            if lo + 2 <= hi {
                add(lo + 2, b.wrapping_sub(c));
            }
            if lo + 3 == hi {
                add(lo + 3, c);
            }
            return 0;
        }
    }
    if bins.is_empty() {
        return 0;
    }
    let mut bump = |key: u32| {
        let i = key as usize;
        let p = if TRUST {
            // The shared validation checked all indices against this exact suffix.
            // Keys stay immutable throughout updates to the disjoint bins.
            unsafe { bins.get_unchecked_mut(i) }
        } else {
            let j = if i < bins.len() { i } else { 0 };
            &mut bins[j]
        };
        *p = p.wrapping_add(1);
    };
    for group in keys.chunks_exact(8) {
        for &k in group {
            bump(k);
        }
    }
    for &k in &keys[(keys.len() / 8) * 8..] {
        bump(k);
    }
    0
}

macro_rules! export {
    ($name:ident,$mode:literal) => {
        // The ABI requires one initialized exclusive slice and a disjoint result slot.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(packet: View, k: u32, out: *mut u64) -> u32 {
            let data = if packet.len == 0 {
                &mut []
            } else {
                unsafe { std::slice::from_raw_parts_mut(packet.ptr, packet.len as usize) }
            };
            unsafe {
                out.write(count::<$mode>(data, k as usize));
            }
            0
        }
    };
}
export!(matched, false);
export!(assumed, true);
