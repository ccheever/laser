//! Dye Shuttle (SPEC.md): 16 shuttles, 32 dye pots, three C functions.
//!
//! `printer` does all the work in safe Rust on borrowed bytes. The three
//! exported functions at the end only turn the caller's pointers into borrows.
#![no_std]

mod printer {
    #![forbid(unsafe_code)]

    /// The 96 bytes of a printer as 48 pairs, numbered like the tags of
    /// `ds_set`. Pair i below 16 is shuttle i: (current pot, hop count).
    /// Pair 16 + j is pot j: (next pot, tint).
    pub type State = [[u8; 2]; 48];

    /// A strip in the input of `ds_pull`: shuttle, offset and length.
    type Descriptor = [u8; 9];

    /// The pair of a shuttle. Taking the remainder changes no valid number.
    fn shuttle(number: u8) -> usize {
        usize::from(number % 16)
    }

    /// The pair of a pot. Taking the remainder changes no valid number.
    fn pot(number: u8) -> usize {
        16 + usize::from(number % 32)
    }

    /// The pot that is `hops` next links after `from`.
    fn follow(state: &State, from: u8, hops: u8) -> u8 {
        let mut at = from;
        for _ in 0..hops {
            at = state[pot(at)][0];
        }
        at
    }

    /// The parts of a descriptor: shuttle, offset and length.
    fn parts(descriptor: &Descriptor) -> (u8, u32, u32) {
        let &[number, a, b, c, d, e, f, g, h] = descriptor;
        (
            number,
            u32::from_le_bytes([a, b, c, d]),
            u32::from_le_bytes([e, f, g, h]),
        )
    }

    /// Print one strip and return the tint it leaves in its pot.
    ///
    /// Works on the complement of the tint. For `rest = !tint` a printed byte
    /// is `!(dye ^ rest)`, and the next complement `!(tint + printed + 1)` is
    /// `rest + (dye ^ rest)`. That is one step less from byte to byte.
    fn print(strip: &mut [u8], pool: &[u8], tint: u8) -> u8 {
        let mut rest = !tint;
        for (out, &dye) in strip.iter_mut().zip(pool) {
            let mix = dye ^ rest;
            *out = !mix;
            rest = rest.wrapping_add(mix);
        }
        !rest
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
        for &[tag, pot, value] in triples {
            if let Some(pair) = state.get_mut(usize::from(tag)) {
                *pair = [pot, value];
            }
        }
        0
    }

    pub fn pull(state: &mut State, input: &[u8], output: &mut [u8]) -> i32 {
        let Some((&count, body)) = input.split_first_chunk::<2>() else {
            return -5;
        };
        let size = 9 * usize::from(u16::from_le_bytes(count));
        let Some((table, pool)) = body.split_at_checked(size) else {
            return -5;
        };
        let (descriptors, _) = table.as_chunks::<9>();

        let mut total = 0_u64;
        for descriptor in descriptors {
            let (number, offset, length) = parts(descriptor);
            if number > 15 {
                return -6;
            }
            if u64::from(offset) + u64::from(length) > pool.len() as u64 {
                return -7;
            }
            total = total.saturating_add(u64::from(length));
        }
        if total > output.len() as u64 {
            return -8;
        }

        let mut free = output;
        for descriptor in descriptors {
            let (number, offset, length) = parts(descriptor);
            // Neither can fail after the checks above.
            let Some(source) = pool.get(offset as usize..) else {
                return -7;
            };
            let Some(strip) = free.split_off_mut(..length as usize) else {
                return -8;
            };
            let [from, hops] = state[shuttle(number)];
            state[pot(from)][1] = print(strip, source, state[pot(from)][1]);
            state[shuttle(number)][0] = follow(state, from, hops);
        }
        total as i32
    }

    pub fn dip(state: &mut State, mask: u16) -> i32 {
        let before = *state;
        for number in 0..16_u8 {
            if (mask >> number) & 1 == 1 {
                let [from, hops] = before[shuttle(number)];
                let to = follow(&before, from, hops);
                state[shuttle(number)][0] = to;
                let tint = &mut state[pot(to)][1];
                *tint = tint.wrapping_add(before[pot(from)][1]);
            }
        }
        0
    }
}

/// # Safety
/// The caller contract of SPEC.md: `s` is a printer, `p` supplies `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_set(s: *mut u8, p: *const u8, n: u32) -> i32 {
    // SAFETY: the 96 bytes of a live printer, this call's alone; any bytes are a State.
    let state = unsafe { &mut *s.cast::<printer::State>() };
    let input = if n == 0 {
        &[]
    } else {
        // SAFETY: n > 0, so p is not null: n initialized bytes that nobody changes during the call.
        unsafe { core::slice::from_raw_parts(p, n as usize) }
    };
    printer::set(state, input)
}

/// # Safety
/// The caller contract of SPEC.md: `s` is a printer, `p` supplies `n` bytes and
/// `q` supplies `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_pull(s: *mut u8, p: *const u8, n: u32, q: *mut u8, cap: u32) -> i32 {
    // SAFETY: the 96 bytes of a live printer, this call's alone; any bytes are a State.
    let state = unsafe { &mut *s.cast::<printer::State>() };
    let input = if n == 0 {
        &[]
    } else {
        // SAFETY: n > 0, so p is not null: n initialized bytes that nobody changes during the call.
        unsafe { core::slice::from_raw_parts(p, n as usize) }
    };
    let output = if cap == 0 {
        &mut []
    } else {
        // SAFETY: cap > 0, so q is not null: cap initialized bytes, this call's alone, apart from s and p.
        unsafe { core::slice::from_raw_parts_mut(q, cap as usize) }
    };
    printer::pull(state, input, output)
}

/// # Safety
/// The caller contract of SPEC.md: `s` is a printer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_dip(s: *mut u8, mask: u16) -> i32 {
    // SAFETY: the 96 bytes of a live printer, this call's alone; any bytes are a State.
    let state = unsafe { &mut *s.cast::<printer::State>() };
    printer::dip(state, mask)
}
