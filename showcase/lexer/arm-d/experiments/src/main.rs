// @ref LLP 0002.003#115-for-ccheever — unverified overridden image, same timed ABI and common harness
use lexer_common::{LexOut, Padded, Refusal, Token};
use std::{cell::RefCell, mem::MaybeUninit};
#[path = "../../src/digest.rs"]
mod digest;

#[repr(C, align(16))]
struct Scratch([MaybeUninit<u64>; 2 * 5793 * 2]);
#[repr(C, align(16))]
struct Frames([MaybeUninit<u8>; EXPERIMENT_FRAME_BYTES]);
struct Storage {
    scratch: Scratch,
    frames: Frames,
    counts: Vec<u64>,
}
thread_local! {
    static STORAGE: RefCell<Storage> = RefCell::new(Storage {
        scratch: Scratch([MaybeUninit::uninit(); 2 * 5793 * 2]),
        frames: Frames([MaybeUninit::uninit(); EXPERIMENT_FRAME_BYTES]),
        counts: vec![0; 20000],
    });
}
extern "C" {
    fn profile_start(start: usize, end: usize, counts: *mut u64) -> *mut std::ffi::c_void;
    fn profile_stop(profile: *mut std::ffi::c_void, outside: *mut u64, failures: *mut u64);
}
include!(concat!(env!("OUT_DIR"), "/image.rs"));

unsafe fn lex(
    src: *const u8,
    n: usize,
    tokens: *mut Token,
    capacity: usize,
    refusals: *mut Refusal,
) -> LexOut {
    STORAGE.with_borrow_mut(|s| {
        let ntok: usize;
        let nref: usize;
        let consumed: usize;
        core::arch::asm!("blr x16",
            in("x16") std::ptr::addr_of!(experiment_image),
            inlateout("x0") src => ntok,
            inlateout("x1") n => nref,
            inlateout("x2") tokens => consumed,
            in("x3") capacity, in("x4") refusals,
            in("x5") s.scratch.0.as_mut_ptr(),
            in("x6") s.frames.0.as_mut_ptr(),
            in("x7") s.counts.as_mut_ptr(),
            clobber_abi("C"),
        );
        LexOut {
            ntok,
            nref,
            consumed,
        }
    })
}

fn main() {
    let start = std::ptr::addr_of!(experiment_image) as usize;
    let end = std::ptr::addr_of!(experiment_image_end) as usize;
    let bytes = unsafe { &experiment_image };
    assert_eq!(end - start, bytes.len(), "loaded image extent");
    let executable = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    eprintln!("UNVERIFIED S4 EXPERIMENT; NO THEOREM; NO RECEIPT; loaded={start:#x} bytes={} imageSha256={} executableSha256={}",
        end-start, digest::sha256(bytes), digest::sha256(&executable));
    STORAGE.with_borrow_mut(|_| {});
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|s| s == "--counts" || s == "--profile")
        && args.len() == 2
    {
        let input = std::fs::read(&args[1]).unwrap();
        let padded = Padded::new(&input);
        let mut tokens = vec![Token::default(); lexer_common::token_bound(input.len())];
        let mut refusals = [Refusal::default(); 20];
        let mut samples = vec![0; (end - start) / 4];
        let profile = args[0] == "--profile";
        let handle = if profile {
            unsafe { profile_start(start, end, samples.as_mut_ptr()) }
        } else {
            std::ptr::null_mut()
        };
        assert!(!profile || !handle.is_null(), "profile thread failed");
        let mut out = LexOut::default();
        for _ in 0..if profile { 1000 } else { 1 } {
            out = unsafe {
                lex(
                    padded.as_ptr(),
                    input.len(),
                    tokens.as_mut_ptr(),
                    tokens.len(),
                    refusals.as_mut_ptr(),
                )
            };
            std::hint::black_box(out);
        }
        eprintln!(
            "{} tokens, {} refusals, {} consumed",
            out.ntok, out.nref, out.consumed
        );
        if profile {
            let mut outside = 0;
            let mut failures = 0;
            unsafe { profile_stop(handle, &mut outside, &mut failures) };
            eprintln!("profile: outside={outside} failures={failures}");
            for (index, count) in samples.iter().enumerate().filter(|(_, c)| **c != 0) {
                println!("{} {count}", 4 * index);
            }
            return;
        }
        STORAGE.with_borrow_mut(|s| {
            for (id, count) in s.counts.iter().enumerate().filter(|(_, c)| **c != 0) {
                println!("{id} {count}");
            }
        });
        return;
    }
    if args.first().is_some_and(|s| s == "--goldens") && args.len() == 2 {
        let count = lexer_common::check_goldens(lex, &args[1]).unwrap();
        println!("{count} projected goldens passed");
        return;
    }
    lexer_common::harness_main("arm-d-UNVERIFIED-experiment", lex)
}
