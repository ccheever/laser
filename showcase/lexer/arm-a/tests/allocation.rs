use lexer_common::{token_bound, Padded, Refusal, Token};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

// [inferred] Test-only instrumentation observes allocation on this test thread.
thread_local! { static ALLOCS: Cell<Option<usize>> = const { Cell::new(None) }; }
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| {
            if let Some(n) = c.get() {
                c.set(Some(n + 1));
            }
        });
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| {
            if let Some(n) = c.get() {
                c.set(Some(n + 1));
            }
        });
        System.realloc(ptr, layout, size)
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn lex_does_not_allocate() {
    let sources = [
        "".into(),
        "style s\n  x=1e308\n  -webkit-name=\"a\\n\\t\\\\\\\"\\`\\$\"\n z=1\n".into(),
        "#fff #ffff #ffffff #ffffffff\n(\nfn test\n)\n".into(),
        format!("{}x{}", "`${".repeat(10_000), "}`".repeat(10_000)),
        "`${".repeat(10_000),
        "1e999\n\"\\q\"\n\"\\\n`abc\n#12\n\tx\n@\n".repeat(5),
    ];
    for src in sources {
        let padded = Padded::new(src.as_bytes());
        let mut toks = vec![Token::default(); token_bound(src.len())];
        let mut refs = [Refusal::default(); 20];
        ALLOCS.with(|c| c.set(Some(0)));
        let out = unsafe {
            lexer_arm_a::lex(
                padded.as_ptr(),
                src.len(),
                toks.as_mut_ptr(),
                toks.len(),
                refs.as_mut_ptr(),
            )
        };
        let allocations = ALLOCS.with(|c| c.replace(None).unwrap());
        assert_eq!(allocations, 0, "{out:?}");
    }
}
