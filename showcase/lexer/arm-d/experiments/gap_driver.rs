// @ref LLP 0002.003#36-benchmark-discipline — counter runs and timing runs use separate objects.
use lexer_common::{LexOut, Refusal, Token};
use std::{cell::RefCell, mem::MaybeUninit};
#[path = "../src/digest.rs"]
mod digest;

thread_local! {
    static MASKS: RefCell<[MaybeUninit<u64>; 8]> = const {
        RefCell::new([MaybeUninit::uninit(); 8])
    };
    #[cfg(gap_private)]
    static PRIVATE: RefCell<(Vec<MaybeUninit<u64>>, Vec<MaybeUninit<u64>>)> = RefCell::new((
        vec![MaybeUninit::uninit(); 25904 / 8],
        vec![MaybeUninit::uninit(); 2 * 5793 * 2]));
}

extern "C" {
    fn gap_usage_sample(out: *mut u64) -> i32;
    #[cfg(not(any(gap_walker, gap_private)))]
    fn arm_c_O3(src: *const u8, n: usize, toks: *mut Token, cap: usize, refs: *mut Refusal) -> LexOut;
    #[cfg(gap_walker)]
    fn vector_ceiling(src: *const u8, n: usize, toks: *mut Token, cap: usize,
        refs: *mut Refusal, masks: *mut MaybeUninit<u64>) -> LexOut;
    #[cfg(gap_counts)]
    static mut gap_counts: u64;
    #[cfg(gap_private)]
    static experiment_image: u8;
}

unsafe fn lex(src: *const u8, n: usize, toks: *mut Token, cap: usize,
    refs: *mut Refusal) -> LexOut {
    #[cfg(gap_walker)]
    { MASKS.with_borrow_mut(|m| vector_ceiling(src, n, toks, cap, refs, m.as_mut_ptr())) }
    #[cfg(not(any(gap_walker, gap_private)))]
    { arm_c_O3(src, n, toks, cap, refs) }
    #[cfg(gap_private)]
    { PRIVATE.with_borrow_mut(|s| {
        let ntok: usize;
        let nref: usize;
        let consumed: usize;
        core::arch::asm!("blr x16",
            in("x16") std::ptr::addr_of!(experiment_image),
            inlateout("x0") src => ntok, inlateout("x1") n => nref,
            inlateout("x2") toks => consumed, in("x3") cap, in("x4") refs,
            in("x5") s.1.as_mut_ptr(), in("x6") s.0.as_mut_ptr(),
            clobber_abi("C"));
        LexOut { ntok, nref, consumed }
    }) }
}

fn main() {
    let executable = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    eprintln!("GAP MEASUREMENT; UNVERIFIED; executableSha256={}", digest::sha256(&executable));
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "--cycles") && args.len() == 3 {
        let mut src = std::fs::read(&args[1]).unwrap();
        let n = src.len();
        src.resize(n + 64, 0);
        let cap = 2*n + 1;
        let mut toks = vec![MaybeUninit::<Token>::uninit(); cap];
        let mut refs = [MaybeUninit::<Refusal>::uninit(); 20];
        let iters: usize = args[2].parse().unwrap();
        let mut call = || unsafe {
            lex(std::hint::black_box(src.as_ptr()), n, toks.as_mut_ptr().cast(), cap, refs.as_mut_ptr().cast())
        };
        for _ in 0..5 { std::hint::black_box(call()); }
        let mut before = [0u64; 4];
        let mut after = [0u64; 4];
        assert_eq!(unsafe { gap_usage_sample(before.as_mut_ptr()) }, 0);
        let start = std::time::Instant::now();
        let mut out = LexOut::default();
        for _ in 0..iters { out = std::hint::black_box(call()); }
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(unsafe { gap_usage_sample(after.as_mut_ptr()) }, 0);
        println!("{{\"iterations\":{iters},\"elapsed_ns\":{elapsed},\"instructions\":{},\"cycles\":{},\"user_ticks\":{},\"system_ticks\":{},\"tokens\":{},\"refusals\":{},\"consumed\":{}}}",
            after[0]-before[0], after[1]-before[1], after[2]-before[2], after[3]-before[3],
            out.ntok, out.nref, out.consumed);
        return;
    }
    #[cfg(gap_counts)]
    if args.first().is_some_and(|s| s == "--counts") && args.len() == 2 {
        let mut src = std::fs::read(&args[1]).unwrap();
        let n = src.len();
        src.resize(n + 64, 0);
        let cap = 2*n + 1;
        let mut toks = vec![MaybeUninit::<Token>::uninit(); cap];
        let mut refs = [MaybeUninit::<Refusal>::uninit(); 20];
        let out = unsafe { lex(src.as_ptr(), n, toks.as_mut_ptr().cast(), cap, refs.as_mut_ptr().cast()) };
        eprintln!("tokens={} refusals={} consumed={}", out.ntok, out.nref, out.consumed);
        let count: usize = env!("GAP_BLOCKS").parse().unwrap();
        let base = std::ptr::addr_of!(gap_counts);
        for i in 0..count {
            println!("{} {}", i, unsafe { base.add(i).read_volatile() });
        }
        return;
    }
    if args.first().is_some_and(|s| s == "--goldens") && args.len() == 2 {
        println!("{} projected goldens passed", lexer_common::check_goldens(lex, &args[1]).unwrap());
    } else {
        lexer_common::harness_main("GAP-UNVERIFIED", lex);
    }
}
