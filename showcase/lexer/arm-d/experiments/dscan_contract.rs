// [inferred] Compare the actual spliced image with exact shape words, with
// precisely n+64 bytes before an unreadable page and canaries on all buffers.
use lexer_common::{token_bound, LexOut, Refusal, Token};
use std::ffi::c_void;

extern "C" {
    static shape_image: [u8; 24420];
    static variant_image: [u8; 24420];
    fn getpagesize() -> i32;
    fn mmap(a: *mut c_void, n: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut c_void;
    fn mprotect(a: *mut c_void, n: usize, prot: i32) -> i32;
    fn munmap(a: *mut c_void, n: usize) -> i32;
}

struct Source {
    base: *mut c_void,
    size: usize,
    bytes: *mut u8,
}
impl Source {
    unsafe fn new(input: &[u8]) -> Self {
        let page = getpagesize() as usize;
        let accessible = (input.len() + 64).div_ceil(page) * page;
        let size = accessible + 2 * page;
        let base = mmap(std::ptr::null_mut(), size, 3, 0x1002, -1, 0);
        assert_ne!(base as isize, -1);
        let end = base.cast::<u8>().add(page + accessible);
        assert_eq!(mprotect(base, page, 0), 0);
        assert_eq!(mprotect(end.cast(), page, 0), 0);
        let bytes = end.sub(input.len() + 64);
        std::ptr::copy_nonoverlapping(input.as_ptr(), bytes, input.len());
        std::ptr::write_bytes(bytes.add(input.len()), 10, 64);
        assert_eq!(
            mprotect(base.cast::<u8>().add(page).cast(), accessible, 1),
            0
        );
        Self { base, size, bytes }
    }
}
impl Drop for Source {
    fn drop(&mut self) {
        assert_eq!(unsafe { munmap(self.base, self.size) }, 0);
    }
}

unsafe fn call(
    entry: usize,
    src: *const u8,
    n: usize,
    toks: *mut Token,
    cap: usize,
    refs: *mut Refusal,
    scratch: *mut u64,
    frames: *mut u128,
) -> LexOut {
    let ntok: usize;
    let nref: usize;
    let consumed: usize;
    core::arch::asm!("blr x16",
        in("x16") entry,
        inlateout("x0") src => ntok,
        inlateout("x1") n => nref,
        inlateout("x2") toks => consumed,
        in("x3") cap, in("x4") refs,
        in("x5") scratch, in("x6") frames,
        clobber_abi("C"),
    );
    LexOut {
        ntok,
        nref,
        consumed,
    }
}

fn token(t: &Token) -> [u32; 4] {
    [t.start, t.end, t.line, t.col_kind]
}
fn refusal(r: &Refusal) -> [u32; 3] {
    [r.id, r.line, r.col]
}

fn check(input: &[u8]) {
    let cap = token_bound(input.len());
    let sentinel = 0xa5a5a5a5;
    let empty = Token {
        start: sentinel,
        end: sentinel,
        line: sentinel,
        col_kind: sentinel,
    };
    let refuse = Refusal {
        id: sentinel,
        line: sentinel,
        col: sentinel,
    };
    let mut results = Vec::new();
    unsafe {
        let src = Source::new(input);
        for entry in [
            std::ptr::addr_of!(shape_image) as usize,
            std::ptr::addr_of!(variant_image) as usize,
        ] {
            let mut toks = vec![empty; cap + 2];
            let mut refs = vec![refuse; 22];
            let mut scratch = vec![u64::MAX; 2 * 5793 * 2 + 2];
            let mut frames = vec![u128::MAX; 25904 / 16 + 2];
            let out = call(
                entry,
                src.bytes,
                input.len(),
                toks.as_mut_ptr().add(1),
                cap,
                refs.as_mut_ptr().add(1),
                scratch.as_mut_ptr().add(1),
                frames.as_mut_ptr().add(1),
            );
            assert!(out.ntok <= cap && out.nref <= 20 && out.consumed <= input.len());
            assert_eq!(token(&toks[0]), [sentinel; 4]);
            assert_eq!(token(toks.last().unwrap()), [sentinel; 4]);
            assert_eq!(refusal(&refs[0]), [sentinel; 3]);
            assert_eq!(refusal(refs.last().unwrap()), [sentinel; 3]);
            assert_eq!(scratch[0], u64::MAX);
            assert_eq!(*scratch.last().unwrap(), u64::MAX);
            assert_eq!(frames[0], u128::MAX);
            assert_eq!(*frames.last().unwrap(), u128::MAX);
            let toks = if out.nref == 0 {
                toks[1..1 + out.ntok].iter().map(token).collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let refs = refs[1..1 + out.nref]
                .iter()
                .map(refusal)
                .collect::<Vec<_>>();
            results.push((out.ntok, out.nref, out.consumed, toks, refs));
        }
    }
    // [inferred] Counts include unobserved tokens on refusal, a stronger
    // comparison here than the public refusal-only observation.
    assert_eq!(results[0], results[1], "input length {}", input.len());
}

fn main() {
    let mut lengths: Vec<usize> = (0..=96).collect();
    lengths.extend([
        127, 128, 129, 255, 256, 257, 1023, 1024, 1025, 65535, 65536, 65537,
    ]);
    let mut count = 0;
    for n in lengths {
        let a = "a".repeat(n);
        for s in [
            a.clone(),
            format!("{a}-Z9_tail"),
            format!("{a}-_tail"),
            format!("//{a}"),
            format!("//{a}\nq"),
            format!("\"{a}\""),
            format!("\"{a}"),
            format!("\"{a}\\"),
            format!("\"{a}\\q\""),
            format!("\"{a}\\n\""),
            format!("\"{a}\\\"x\"\nq"),
            format!("\"{a}\" \r\nnext"),
            format!("\"{a}\u{2003}"),
            format!("{a}\r\n  x: \"tail\""),
            format!("\"{a}\nq"),
        ] {
            check(s.as_bytes());
            count += 1;
        }
    }
    check(b"");
    check(&b"a \"oops\\q\"\n".repeat(25));
    count += 2;
    println!("{count} actual-image differential/guard-page/canary cases passed");
}
