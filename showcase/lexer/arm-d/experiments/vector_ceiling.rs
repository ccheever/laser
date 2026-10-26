// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — classify and walk inside the timed call.
use lexer_common::{LexOut, Refusal, Token};
use std::{cell::RefCell, mem::MaybeUninit};
#[path = "../src/digest.rs"]
mod digest;

thread_local! {
    // Maximum contractual input, plus the sentinel. Allocate before the
    // harness runs; each lex call still writes every mask it uses.
    static MASKS: RefCell<Vec<MaybeUninit<u64>>> = RefCell::new(
        vec![MaybeUninit::uninit(); option_env!("VECTOR_MASK_WORDS")
            .map_or(5 * (16_777_214_usize.div_ceil(16) + 1), |s| s.parse().unwrap())]);
}
extern "C" {
    fn vector_ceiling(
        src: *const u8,
        n: usize,
        toks: *mut Token,
        capacity: usize,
        refs: *mut Refusal,
        masks: *mut MaybeUninit<u64>,
    ) -> LexOut;
}
unsafe fn lex(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    capacity: usize,
    refs: *mut Refusal,
) -> LexOut {
    MASKS.with_borrow_mut(|m| vector_ceiling(src, n, toks, capacity, refs, m.as_mut_ptr()))
}
fn main() {
    MASKS.with_borrow_mut(|_| {});
    let executable = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    eprintln!(
        "UNVERIFIED VECTOR C CEILING; NO THEOREM; NO RECEIPT; executableSha256={}",
        digest::sha256(&executable)
    );
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "--goldens") && args.len() == 2 {
        println!(
            "{} projected goldens passed",
            lexer_common::check_goldens(lex, &args[1]).unwrap()
        );
    } else {
        lexer_common::harness_main("vector-C-UNVERIFIED", lex);
    }
}
