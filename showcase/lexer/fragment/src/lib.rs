//! [observed] Scalar fragment through the ordinary C emitter and shared harness.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — direct caller records through one FFI call
use lexer_common::{LexOut, Refusal, Token};
use std::{cell::RefCell, mem::MaybeUninit};

// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller owns both disjoint 5793-entry Level partitions.
#[repr(C, align(8))]
pub struct Scratch {
    storage: [MaybeUninit<u64>; 2 * 5793 * 2],
}
impl Scratch {
    pub const fn new() -> Self {
        Self {
            storage: [MaybeUninit::uninit(); 2 * 5793 * 2],
        }
    }
}
impl Default for Scratch {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    // Separate static storage for concurrent callers; RefCell also rejects reentry.
    static SCRATCH: RefCell<Scratch> = const { RefCell::new(Scratch::new()) };
}

extern "C" {
    fn fragment_c_O3(
        src: *const u8,
        n: usize,
        toks: *mut Token,
        tok_cap: usize,
        refs: *mut Refusal,
        scratch: *mut Scratch,
        scratch_bytes: usize,
    ) -> LexOut;
}

/// # Safety
/// [inferred] Obey CONTRACT.md's padding, UTF-8, capacities, alignment and disjointness.
pub unsafe fn lex(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    SCRATCH.with_borrow_mut(|scratch| lex_with_scratch(src, n, toks, tok_cap, refs, scratch))
}

/// # Safety
/// [inferred] Obey CONTRACT.md and provide scratch disjoint from input and outputs.
/// The caller may reuse scratch without clearing it; initialization stays in lex_spans.
pub unsafe fn lex_with_scratch(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
    scratch: &mut Scratch,
) -> LexOut {
    fragment_c_O3(
        src,
        n,
        toks,
        tok_cap,
        refs,
        scratch,
        std::mem::size_of::<Scratch>(),
    )
}

#[cfg(test)]
mod tests;
