//! [observed] Laser span lexer through the existing C emitter; see ../NOTES.md.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — one FFI call, direct output records
use lexer_common::{LexOut, Refusal, Token};

extern "C" {
    fn arm_c_O0(
        src: *const u8,
        n: usize,
        toks: *mut Token,
        tok_cap: usize,
        refs: *mut Refusal,
    ) -> LexOut;
    fn arm_c_O3(
        src: *const u8,
        n: usize,
        toks: *mut Token,
        tok_cap: usize,
        refs: *mut Refusal,
    ) -> LexOut;
}

/// [inferred] Requires lexer_common's padding, size, capacity, disjointness and alignment contract.
pub unsafe fn lex_o0(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    arm_c_O0(src, n, toks, tok_cap, refs)
}

/// [inferred] Requires lexer_common's padding, size, capacity, disjointness and alignment contract.
pub unsafe fn lex_o3(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    arm_c_O3(src, n, toks, tok_cap, refs)
}

#[cfg(test)]
mod tests;
