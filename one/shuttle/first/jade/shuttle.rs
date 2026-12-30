//! Dye Shuttle, as described in SPEC.md. NOTES.md says why every call is
//! safe and ends, and `sh verify.sh` builds this file and checks that.
#![no_std]

/// The printer itself, in safe Rust.
mod printer {
    #![forbid(unsafe_code)]

    /// 16 shuttles of two bytes (current pot, hop count), then 32 pots of two
    /// bytes (next pot, tint).
    pub type State = [u8; 96];

    /// Where shuttle `i` keeps its current pot. Its hop count comes next.
    fn shuttle(i: u8) -> usize {
        2 * usize::from(i & 15)
    }

    /// Where pot `j` keeps its next pot. Its tint comes next.
    fn pot(j: u8) -> usize {
        32 + 2 * usize::from(j & 31)
    }

    /// The pot that shuttle `i` gets to when it moves once.
    fn destination(state: &State, i: u8) -> u8 {
        let mut at = state[shuttle(i)];
        for _ in 0..state[shuttle(i) + 1] {
            at = state[pot(at)];
        }
        at
    }

    pub fn set(state: &mut State, input: &[u8]) -> i32 {
        let (triples, rest) = input.as_chunks::<3>();
        if !rest.is_empty() {
            return -1;
        }
        for &[tag, pot, value] in triples {
            if tag > 47 {
                return -2;
            }
            if pot > 31 {
                return -3;
            }
            if tag < 16 && value > 7 {
                return -4;
            }
        }
        // Tags number the pairs of bytes in the state.
        let (pairs, _) = state.as_chunks_mut::<2>();
        for &[tag, pot, value] in triples {
            if let Some(pair) = pairs.get_mut(usize::from(tag)) {
                *pair = [pot, value];
            }
        }
        0
    }

    /// The shuttle, offset and length in a descriptor.
    fn fields(descriptor: &[u8; 9]) -> (u8, usize, usize) {
        let [shuttle, a, b, c, d, e, f, g, h] = *descriptor;
        let offset = u32::from_le_bytes([a, b, c, d]);
        let length = u32::from_le_bytes([e, f, g, h]);
        (shuttle, offset as usize, length as usize)
    }

    /// Print `strip` from a pot with this tint. Returns the pot's new tint.
    fn print(strip: &[u8], output: &mut [u8], mut tint: u8) -> u8 {
        // The next tint is tint + 1 + printed. An opaque 1 keeps LLVM from
        // adding it last, which would make each byte wait for three
        // instructions in a row in place of two.
        let one = core::hint::black_box(1_u8);
        for (printed, &dye) in output.iter_mut().zip(strip) {
            *printed = dye ^ tint;
            tint = tint.wrapping_add(one).wrapping_add(*printed);
        }
        tint
    }

    pub fn pull(state: &mut State, input: &[u8], mut output: &mut [u8]) -> i32 {
        let Some((count, rest)) = input.split_first_chunk::<2>() else {
            return -5;
        };
        let count = usize::from(u16::from_le_bytes(*count));
        let Some((table, pool)) = rest.split_at_checked(9 * count) else {
            return -5;
        };
        let (descriptors, _) = table.as_chunks::<9>();

        // Find every error before the first change.
        let mut total = 0_u64;
        for descriptor in descriptors {
            let (i, offset, length) = fields(descriptor);
            if i > 15 {
                return -6;
            }
            if offset + length > pool.len() {
                return -7;
            }
            // Never wraps, with fewer than 2^16 lengths below 2^32.
            total = total.wrapping_add(length as u64);
        }
        if total > output.len() as u64 {
            return -8;
        }

        for descriptor in descriptors {
            let (i, offset, length) = fields(descriptor);
            // The first pass has shown that both of these are there.
            let Some(strip) = pool.get(offset..offset + length) else {
                return -7;
            };
            let Some((printed, later)) = output.split_at_mut_checked(length) else {
                return -8;
            };
            let tint = pot(state[shuttle(i)]) + 1;
            state[tint] = print(strip, printed, state[tint]);
            state[shuttle(i)] = destination(state, i);
            output = later;
        }
        total as i32
    }

    pub fn dip(state: &mut State, mask: u16) -> i32 {
        let old = *state;
        let mut left = mask;
        for _ in 0..mask.count_ones() {
            // The lowest shuttle that is left, and then the others.
            let i = left.trailing_zeros() as u8;
            left &= left.wrapping_sub(1);
            let from = old[shuttle(i)];
            let to = destination(&old, i);
            state[shuttle(i)] = to;
            let tint = pot(to) + 1;
            state[tint] = state[tint].wrapping_add(old[pot(from) + 1]);
        }
        0
    }
}

/// # Safety
/// As in SPEC.md: `s` has the 96 bytes of a printer and `p` has `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_set(s: *mut u8, p: *const u8, n: u32) -> i32 {
    let state = unsafe { &mut *s.cast::<[u8; 96]>() };
    let input = if n == 0 { &[] } else { unsafe { core::slice::from_raw_parts(p, n as usize) } };
    printer::set(state, input)
}

/// # Safety
/// As in SPEC.md: `s` has the 96 bytes of a printer, `p` has `n` bytes and `q`
/// has `cap` bytes. None of them overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_pull(s: *mut u8, p: *const u8, n: u32, q: *mut u8, cap: u32) -> i32 {
    let state = unsafe { &mut *s.cast::<[u8; 96]>() };
    let input = if n == 0 { &[] } else { unsafe { core::slice::from_raw_parts(p, n as usize) } };
    let output = if cap == 0 { &mut [] } else { unsafe { core::slice::from_raw_parts_mut(q, cap as usize) } };
    printer::pull(state, input, output)
}

/// # Safety
/// As in SPEC.md: `s` has the 96 bytes of a printer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_dip(s: *mut u8, mask: u16) -> i32 {
    let state = unsafe { &mut *s.cast::<[u8; 96]>() };
    printer::dip(state, mask)
}
