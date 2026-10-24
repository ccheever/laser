//! [observed] Scalar fragment through the ordinary C emitter and shared harness.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — direct caller records through one FFI call
use lexer_common::{LexOut, Refusal, Token};

extern "C" {
    fn fragment_c_O3(
        src: *const u8,
        n: usize,
        toks: *mut Token,
        tok_cap: usize,
        refs: *mut Refusal,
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
    fragment_c_O3(src, n, toks, tok_cap, refs)
}

#[cfg(test)]
mod tests;
