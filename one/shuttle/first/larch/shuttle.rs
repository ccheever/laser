//! Dye Shuttle: the three calls of SPEC.md on the 96 bytes of a strip printer.
//!
//! First comes the algorithm, in safe Rust, then the C boundary, the only
//! functions with `unsafe`. NOTES.md says how `verify.sh` checks both.

#![no_std]

/// Two bytes for each of 16 shuttles, [pot, hops], and after them two bytes
/// for each of 32 pots, [next, tint]. No function relies on more than that:
/// a byte of the state that serves as an index is masked first.
type State = [[u8; 2]; 48];

const POT: usize = 0;
const HOPS: usize = 1;
const NEXT: usize = 0;
const TINT: usize = 1;

/// The place of a shuttle in the state.
fn shuttle_at(shuttle: u8) -> usize {
    usize::from(shuttle & 15)
}

/// The place of a pot in the state.
fn pot_at(pot: u8) -> usize {
    16 + usize::from(pot & 31)
}

/// The pot reached from `start` after `hops` links.
fn walk(state: &State, start: u8, hops: u8) -> u8 {
    let mut pot = start;
    for _ in 0..hops {
        pot = state[pot_at(pot)][NEXT];
    }
    pot
}

fn set(state: &mut State, input: &[u8]) -> i32 {
    let (triples, []) = input.as_chunks::<3>() else {
        return -1;
    };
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
        // The tags number the pairs of the state, and all are below 48 now.
        if let Some(pair) = state.get_mut(usize::from(tag)) {
            *pair = [pot, value];
        }
    }
    0
}

/// Shuttle, offset and length of a descriptor. The last two are below 2^32,
/// so that their sum is exact below, whether it could saturate or not.
fn fields(descriptor: &[u8; 9]) -> (u8, usize, usize) {
    let [shuttle, o0, o1, o2, o3, l0, l1, l2, l3] = *descriptor;
    let offset = u32::from_le_bytes([o0, o1, o2, o3]);
    let length = u32::from_le_bytes([l0, l1, l2, l3]);
    (shuttle, offset as usize, length as usize)
}

/// Prints `ink` into `strip` and returns the tint that this leaves in the pot.
///
/// A byte prints c = ink ^ tint and leaves tint + c + 1. In terms of the
/// complement u = !tint that is c = !(ink ^ u) and u + (ink ^ u), which has
/// one addition less in the chain from byte to byte.
fn print(ink: &[u8], strip: &mut [u8], tint: u8) -> u8 {
    let mut u = !tint;
    for (out, &byte) in strip.iter_mut().zip(ink) {
        let mixed = byte ^ u;
        *out = !mixed;
        u = u.wrapping_add(mixed);
    }
    !u
}

fn pull(state: &mut State, input: &[u8], output: &mut [u8]) -> i32 {
    let Some((&count, rest)) = input.split_first_chunk::<2>() else {
        return -5;
    };
    let size = 9 * usize::from(u16::from_le_bytes(count));
    let Some((table, pool)) = rest.split_at_checked(size) else {
        return -5;
    };
    let (descriptors, _) = table.as_chunks::<9>();

    let mut total = 0_usize;
    for descriptor in descriptors {
        let (shuttle, offset, length) = fields(descriptor);
        if shuttle > 15 {
            return -6;
        }
        if offset.saturating_add(length) > pool.len() {
            return -7;
        }
        total = total.saturating_add(length);
    }
    if total > output.len() {
        return -8;
    }

    // From here on nothing fails: the loop above has checked every strip.
    let mut free = output;
    for descriptor in descriptors {
        let (shuttle, offset, length) = fields(descriptor);
        let Some(ink) = pool.get(offset..offset.saturating_add(length)) else {
            return -7;
        };
        let Some((strip, rest)) = free.split_at_mut_checked(length) else {
            return -8;
        };
        free = rest;
        let shuttle = shuttle_at(shuttle);
        let start = state[shuttle][POT];
        let pot = pot_at(start);
        state[pot][TINT] = print(ink, strip, state[pot][TINT]);
        state[shuttle][POT] = walk(state, start, state[shuttle][HOPS]);
    }
    total as i32
}

fn dip(state: &mut State, mask: u16) -> i32 {
    let entry = *state;
    for i in 0..16 {
        if mask >> i & 1 == 1 {
            let shuttle = shuttle_at(i);
            let start = entry[shuttle][POT];
            let end = walk(&entry, start, entry[shuttle][HOPS]);
            let tint = &mut state[pot_at(end)][TINT];
            *tint = tint.wrapping_add(entry[pot_at(start)][TINT]);
            state[shuttle][POT] = end;
        }
    }
    0
}

// ---- C boundary ----
//
// SAFETY refers to the caller contract in SPEC.md. All references end with
// the call, as there is nothing that could keep one.
//
// `s: &mut State` is a plain pointer in the C ABI. The caller passes the 96
// live, initialized, readable and writable bytes of a printer, disjoint from
// p and q, for this call alone. Any 96 bytes are a State, of alignment one.

/// The `n` bytes at `p`.
unsafe fn readable<'a>(p: *const u8, n: u32) -> &'a [u8] {
    if n == 0 {
        return &[]; // p may be null or point to a byte of something else
    }
    // SAFETY: the caller supplies n live, initialized, readable bytes at p in
    // one allocation, which nobody writes during the call. n < 2^31.
    unsafe { core::slice::from_raw_parts(p, n as usize) }
}

/// The `cap` bytes at `q`.
unsafe fn writable<'a>(q: *mut u8, cap: u32) -> &'a mut [u8] {
    if cap == 0 {
        return &mut [];
    }
    // SAFETY: as above, and the bytes at q are writable and disjoint from
    // those at s and p. A call makes this slice once. cap < 2^31.
    unsafe { core::slice::from_raw_parts_mut(q, cap as usize) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_set(s: &mut State, p: *const u8, n: u32) -> i32 {
    set(s, unsafe { readable(p, n) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ds_pull(
    s: &mut State,
    p: *const u8,
    n: u32,
    q: *mut u8,
    cap: u32,
) -> i32 {
    pull(s, unsafe { readable(p, n) }, unsafe { writable(q, cap) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ds_dip(s: &mut State, mask: u16) -> i32 {
    dip(s, mask)
}
