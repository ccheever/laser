// [inferred] Compare adjacent quote-only stages using exact frozen words, with
// precisely n+64 bytes before an unreadable page and canaries on all buffers.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Token { start: u32, end: u32, line: u32, col_kind: u32 }
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Refusal { id: u32, line: u32, col: u32 }
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LexOut { ntok: usize, nref: usize, consumed: usize }
fn token_bound(n: usize) -> usize { 2*n+1 }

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

fn unicode_campaign(max_seconds: u64) {
    let start = std::time::Instant::now();
    let alphabet = ['a', '"', '\\', '\n', '\r', '\t', '\0', ' ', '\u{85}', '\u{a0}',
        '\u{1680}', '\u{2000}', '\u{2003}', '\u{200a}', '\u{2028}', '\u{2029}',
        '\u{202f}', '\u{205f}', '\u{3000}', 'é', '中', '🦀'];
    let mut random = 0xa75c_5d03_32d6_3d8fu64;
    for count in 0u64.. {
        let mut input = if count%2 == 0 { b"x: ".to_vec() } else { Vec::new() };
        input.push(b'"');
        input.extend(std::iter::repeat_n(b'a', [0usize,7,15,16,31,32,63,64][(count%8) as usize]));
        for _ in 0..1+(count/8%32) {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let mut encoded = [0u8; 4];
            input.extend_from_slice(alphabet[(random%alphabet.len() as u64) as usize].encode_utf8(&mut encoded).as_bytes());
        }
        if count%3 != 0 { input.extend_from_slice(b"\"\nnext"); }
        assert!(std::str::from_utf8(&input).is_ok());
        check(&input);
        if count%262144 == 0 {
            println!("unicode cases={} seconds={:.3}",count+1,start.elapsed().as_secs_f64());
            if start.elapsed().as_secs() >= max_seconds {
                println!("UNICODE WINDOW COMPLETE {} cases",count+1);
                return;
            }
        }
    }
}

fn main() {
    let start = std::time::Instant::now();
    let max_seconds: u64 = std::env::var("QUOTE_NATIVE_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(1800);
    if std::env::var_os("QUOTE_NATIVE_UNICODE").is_some() {
        unicode_campaign(max_seconds);
        return;
    }
    let mut count = 0u64;
    for campaign in 0u64..64 {
        for sample in 0u64..268435456 {
            let ordinary = [0usize,7,15,16,31,32,63,64][((sample+campaign)%8) as usize];
            let mut input = match (sample/8+campaign)%4 {
                0 => Vec::new(),
                1 => b"abc ".to_vec(),
                2 => b"  x: ".to_vec(),
                _ => b"\nattr ".to_vec(),
            };
            input.push(b'"');
            input.extend(std::iter::repeat_n(b'a', ordinary));
            input.extend_from_slice(&[(sample%128) as u8,(sample/128%128) as u8,
                (sample/16384%128) as u8,(sample/2097152%128) as u8]);
            match (sample/32+campaign)%6 {
                0 => input.extend_from_slice(b"\"\n"),
                1 => {},
                2 => input.extend_from_slice(b"\\n\"  "),
                3 => input.extend_from_slice("\"\u{2003}".as_bytes()),
                4 => input.extend_from_slice(b"\\q\"\r\nnext"),
                _ => input.extend_from_slice(b"\" \r\nnext"),
            }
            check(&input);
            count += 1;
            if sample%262144 == 0 {
                println!("native search cases={count} campaign={campaign} sample={sample} seconds={:.3}",start.elapsed().as_secs_f64());
                if start.elapsed().as_secs() >= max_seconds {
                    println!("NATIVE SEARCH WINDOW COMPLETE {count} cases");
                    return;
                }
            }
        }
    }
}
