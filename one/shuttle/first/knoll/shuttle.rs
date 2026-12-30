//! Dye Shuttle, see SPEC.md for the interface and NOTES.md for what is proved.
#![no_std]
#![deny(unsafe_code)]

use vstd::prelude::*;

verus! {

global size_of usize == 8;

/// Facts on bits that the prover does not know by itself. It does know that
/// x % 32 < 32. With these, x & 31, x << 8 and x | y do as well.
mod bits {
    use vstd::prelude::*;

    pub broadcast proof fn masked(x: u8, m: u8)
        ensures
            #[trigger] (x & m) <= m,
    {
        assert(x & m <= m) by (bit_vector);
    }

    pub broadcast proof fn masked_word(x: usize, m: usize)
        ensures
            #[trigger] (x & m) <= m,
    {
        assert(x & m <= m) by (bit_vector);
    }

    pub broadcast proof fn shifted_word(x: usize)
        requires
            x <= 0xffff_ffff,
        ensures
            #[trigger] (x << 8) == 256 * x,
    {
        assert(x << 8 == 256 * x) by (bit_vector)
            requires
                x <= 0xffff_ffff,
        ;
    }

    pub broadcast proof fn joined_word(x: usize, y: usize)
        requires
            x <= 0xffff_ffff,
            y <= 0xffff_ffff,
        ensures
            #[trigger] (x | y) <= x + y,
    {
        assert(x | y <= x + y) by (bit_vector)
            requires
                x <= 0xffff_ffff,
                y <= 0xffff_ffff,
        ;
    }

    pub broadcast group all {
        masked,
        masked_word,
        shifted_word,
        joined_word,
    }
}

/// The printer. No unsafe code, no panics, and each loop states what decreases.
/// A state of any 96 bytes will do for that: the remainders keep all indices in
/// range, and change nothing in the states that the interface can reach. They also
/// let the compiler see that no index needs a check.
mod dye {
    #![forbid(unsafe_code)]

    use vstd::prelude::*;

    broadcast use crate::bits::all;

    /// Unsigned four-byte little-endian number at `at`.
    #[inline(always)]
    fn long(d: &[u8], at: usize) -> (r: usize)
        requires
            at + 4 <= d.len(),
        ensures
            r <= 0xffff_ffff,
    {
        let r: u32 = d[at] as u32 | (d[at + 1] as u32) << 8 | (d[at + 2] as u32) << 16
            | (d[at + 3] as u32) << 24;
        r as usize
    }

    /// The pot reached from `pot` after exactly `hops` next links.
    #[inline(always)]
    fn walk(s: &[u8; 96], pot: u8, hops: u8) -> (r: u8) {
        let mut pot = pot;
        let mut left = hops;
        while left > 0
            decreases left,
        {
            pot = s[32 + 2 * (pot % 32) as usize];
            left = left - 1;
        }
        pot
    }

    /// Print one strip and return the tint that it leaves. For u = !tint the step
    /// tint' = tint + (x ^ tint) + 1 is u' = u + (x ^ u), one addition less.
    #[inline(always)]
    fn print(from: &[u8], to: &mut [u8], tint: u8) -> (r: u8) {
        let mut u = !tint;
        let mut i: usize = 0;
        while i < from.len() && i < to.len()
            decreases from.len() - i,
        {
            let e = from[i] ^ u;
            to[i] = !e;
            u = u.wrapping_add(e);
            i = i + 1;
        }
        !u
    }

    #[inline(always)]
    pub fn set(s: &mut [u8; 96], p: &[u8]) -> (r: i32) {
        if p.len() % 3 != 0 {
            return -1;
        }
        let mut d = p;
        while d.len() >= 3
            decreases d.len(),
        {
            if d[0] > 47 {
                return -2;
            }
            if d[1] > 31 {
                return -3;
            }
            if d[0] < 16 && d[2] > 7 {
                return -4;
            }
            d = &d[3..];
        }
        let mut d = p;
        while d.len() >= 3
            decreases d.len(),
        {
            let at = 2 * (d[0] % 48) as usize;
            s[at] = d[1];
            s[at + 1] = d[2];
            d = &d[3..];
        }
        0
    }

    #[inline(always)]
    pub fn pull(s: &mut [u8; 96], p: &[u8], q: &mut [u8]) -> (r: i32)
        requires
            p.len() <= 0x7fff_ffff,
    {
        if p.len() < 2 {
            return -5;
        }
        let k = p[0] as usize + 256 * p[1] as usize;
        let head = 2 + 9 * k;
        if p.len() < head {
            return -5;
        }
        let list = &p[2..head];
        let pool = &p[head..];

        let mut total: usize = 0;
        let mut d = list;
        while d.len() >= 9
            invariant
                d.len() <= list.len() <= 0x7fff_ffff,
                total + d.len() * 0xffff_ffff <= list.len() * 0xffff_ffff,
            decreases d.len(),
        {
            if d[0] > 15 {
                return -6;
            }
            let len = long(d, 5);
            if long(d, 1) + len > pool.len() {
                return -7;
            }
            total = total + len;
            d = &d[9..];
        }
        if total > q.len() {
            return -8;
        }
        let mut d = list;
        let mut rest = q;
        while d.len() >= 9
            decreases d.len(),
        {
            let at = 2 * (d[0] % 16) as usize;
            let offset = long(d, 1);
            let len = long(d, 5);
            let pot = s[at];
            // Always so after the checks above. Said again it needs no proof.
            if offset + len <= pool.len() && len <= rest.len() {
                let (to, tail) = rest.split_at_mut(len);
                let ink = 33 + 2 * (pot % 32) as usize;
                s[ink] = print(&pool[offset..offset + len], to, s[ink]);
                rest = tail;
            }
            s[at] = walk(s, pot, s[at + 1]);
            d = &d[9..];
        }
        total as i32
    }

    #[inline(always)]
    pub fn dip(s: &mut [u8; 96], mask: u16) {
        let mut old = [0u8; 32];
        let mut j: usize = 0;
        while j < 32
            decreases 32 - j,
        {
            old[j] = s[33 + 2 * j];
            j = j + 1;
        }
        let mut i: usize = 0;
        while i < 16
            decreases 16 - i,
        {
            if (mask >> i) & 1 == 1 {
                let from = s[2 * i];
                let to = walk(s, from, s[2 * i + 1]);
                s[2 * i] = to;
                let ink = 33 + 2 * (to % 32) as usize;
                s[ink] = s[ink].wrapping_add(old[(from % 32) as usize]);
            }
            i = i + 1;
        }
    }
}

// The C boundary. The prover believes the three functions borrow_* and what the
// three exported functions require of their caller. verify.sh accepts them only as
// they are here. NOTES.md justifies each line from SPEC.md.

/// The 96 bytes at s are initialized, readable, writable and nobody else's.
uninterp spec fn printer(s: *mut u8) -> bool;

/// If n > 0, the n bytes at p are initialized, readable and stay as they are.
uninterp spec fn readable(p: *const u8, n: u32) -> bool;

/// If cap > 0, the cap bytes at q are initialized, readable, writable and nobody else's.
uninterp spec fn writable(q: *mut u8, cap: u32) -> bool;

#[allow(unsafe_code)]
#[inline(always)]
#[verifier::external_body]
fn borrow_state<'a>(s: *mut u8) -> (r: &'a mut [u8; 96])
    requires
        printer(s),
{
    unsafe { &mut *s.cast::<[u8; 96]>() }
}

#[allow(unsafe_code)]
#[inline(always)]
#[verifier::external_body]
fn borrow_input<'a>(p: *const u8, n: u32) -> (r: &'a [u8])
    requires
        readable(p, n),
    ensures
        r.len() == n,
{
    if n == 0 { &[] } else { unsafe { ::core::slice::from_raw_parts(p, n as usize) } }
}

#[allow(unsafe_code)]
#[inline(always)]
#[verifier::external_body]
fn borrow_output<'a>(q: *mut u8, cap: u32) -> (r: &'a mut [u8])
    requires
        writable(q, cap),
    ensures
        r.len() == cap,
{
    if cap == 0 { &mut [] } else { unsafe { ::core::slice::from_raw_parts_mut(q, cap as usize) } }
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
#[verifier::assume_unsupported_attributes]
unsafe extern "C" fn ds_set(s: *mut u8, p: *const u8, n: u32) -> i32
    requires
        printer(s),
        readable(p, n),
        n <= 0x7fff_ffff,
{
    dye::set(borrow_state(s), borrow_input(p, n))
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
#[verifier::assume_unsupported_attributes]
unsafe extern "C" fn ds_pull(s: *mut u8, p: *const u8, n: u32, q: *mut u8, cap: u32) -> i32
    requires
        printer(s),
        readable(p, n),
        writable(q, cap),
        n <= 0x7fff_ffff,
        cap <= 0x7fff_ffff,
{
    dye::pull(borrow_state(s), borrow_input(p, n), borrow_output(q, cap))
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
#[verifier::assume_unsupported_attributes]
unsafe extern "C" fn ds_dip(s: *mut u8, mask: u16) -> i32
    requires
        printer(s),
{
    dye::dip(borrow_state(s), mask);
    0
}

} // verus!
