//! [inferred] Unverified, padded, allocation-free Arm64 span lexer.
// @ref LLP 0002.003#36-benchmark-discipline — strong unverified arm with the frozen span ABI
use std::cell::RefCell;
use std::mem::MaybeUninit;

pub use lexer_common::token_bound;
pub use lexer_common::{
    check_goldens, harness_main, project, LexFn, LexOut, Padded, Refusal, Token,
};
mod scan;
#[cfg(all(
    test,
    not(any(
        feature = "no-output",
        feature = "no-state",
        feature = "classify-only",
        feature = "no-ident-output"
    ))
))]
mod tests;

#[derive(Clone, Copy)]
struct Level {
    indent: u32,
    epoch: u32,
}
struct Arena {
    words: Vec<MaybeUninit<u64>>,
    at: usize,
    capacity: usize,
    ends: Vec<scan::End>,
    scans: Vec<CachedScan>,
}
impl Arena {
    fn new(n: usize) -> Self {
        let len = 2 * (n + 2) + 16;
        let mut words = Vec::with_capacity(len);
        // [inferred] MaybeUninit permits uninitialized backing storage. Every
        // slot used by lex is written before being read; reserve is outside it.
        unsafe {
            words.set_len(len);
        }
        Self {
            words,
            at: 0,
            capacity: n,
            ends: Vec::new(),
            scans: Vec::new(),
        }
    }
    unsafe fn bump<T>(&mut self, count: usize) -> *mut T {
        // [inferred] Only Level, u32 and scan::Block use this allocator;
        // their alignment is <= 8. The u64 backing preserves that alignment.
        debug_assert!(std::mem::align_of::<T>() <= 8);
        let words = (count * std::mem::size_of::<T>()).div_ceil(8);
        assert!(self.at + words <= self.words.len());
        let p = self.words.as_mut_ptr().add(self.at).cast::<T>();
        self.at += words;
        p
    }
}
thread_local! {
    // [inferred] Explicitly prepared per thread because LexFn cannot carry an
    // arena argument. RefCell prevents reentrant/aliased access to its scratch.
    static SCRATCH: RefCell<Option<Arena>> = const { RefCell::new(None) };
}
/// [inferred] Reserve the bump arena on the calling thread before lex/timing.
/// Every thread calling lex must first prepare at least its maximum input size.
pub fn prepare(n: usize) {
    assert!(n <= 16_777_214);
    SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        if scratch.as_ref().is_none_or(|s| s.capacity < n) {
            *scratch = Some(Arena::new(n));
        }
    });
}

/// [inferred] Endpoint caches exist only in scan-ablation builds and are
/// constructed outside timing. Ordinary builds reserve scratch only.
#[derive(Clone, Copy, Default)]
struct CachedScan {
    kind: u32,
    end: u32,
}
pub const SCAN_ABLATION: bool = cfg!(feature = "ablate-ident")
    || cfg!(feature = "ablate-space")
    || cfg!(feature = "ablate-line")
    || cfg!(feature = "ablate-quoted")
    || cfg!(feature = "ablate-number")
    || cfg!(feature = "ablate-template")
    || cfg!(feature = "ablate-punct");
pub fn prepare_input(bytes: &[u8]) {
    prepare(bytes.len());
    if SCAN_ABLATION {
        SCRATCH.with(|cell| {
            let mut scratch = cell.borrow_mut();
            let arena = scratch.as_mut().unwrap();
            let n = bytes.len();
            arena.ends.resize(n + 1, scan::End::default());
            arena.ends[n] = scan::End {
                ident: n as u32,
                space: n as u32,
                line: n as u32,
            };
            for p in (0..n).rev() {
                let next = arena.ends[p + 1];
                let b = bytes[p];
                arena.ends[p] = scan::End {
                    ident: if scan::letter(b)
                        || scan::digit(b)
                        || b == b'_'
                        || (b == b'-' && p + 1 < n && scan::letter(bytes[p + 1]))
                    {
                        next.ident
                    } else {
                        p as u32
                    },
                    space: if matches!(b, b' ' | b'\t') {
                        next.space
                    } else {
                        p as u32
                    },
                    line: if b == b'\n' { p as u32 } else { next.line },
                };
            }
            if cfg!(feature = "ablate-quoted")
                || cfg!(feature = "ablate-number")
                || cfg!(feature = "ablate-template")
                || cfg!(feature = "ablate-punct")
            {
                arena.scans.resize(n + 1, CachedScan::default());
                let padded = Padded::new(bytes);
                let mut frames = vec![0u32; n + 1];
                for p in 0..n {
                    let b = bytes[p];
                    let selected = (cfg!(feature = "ablate-quoted") && b == b'"')
                        || (cfg!(feature = "ablate-template") && b == b'`')
                        || (cfg!(feature = "ablate-number")
                            && scan::digit(b)
                            && (p == 0 || !scan::digit(bytes[p - 1])))
                        || (cfg!(feature = "ablate-punct")
                            && b < 128
                            && !scan::letter(b)
                            && !scan::digit(b)
                            && !matches!(
                                b,
                                b'_' | b'"' | b'`' | b'#' | b' ' | b'\t' | b'\n' | b'-'
                            ));
                    if selected {
                        unsafe {
                            let end = trim(padded.as_ptr(), p, arena.ends[p].line as usize);
                            arena.scans[p] = match scan_token_real(
                                padded.as_ptr(),
                                std::ptr::null(),
                                arena.ends.as_ptr(),
                                p,
                                end,
                                frames.as_mut_ptr(),
                            ) {
                                Ok((kind, end)) => CachedScan {
                                    kind: kind as u32,
                                    end: end as u32,
                                },
                                Err(id) => CachedScan {
                                    kind: id | 0x80000000,
                                    end: p as u32,
                                },
                            };
                        }
                    }
                }
            }
        });
    }
}

struct Output {
    toks: *mut Token,
    ntok: usize,
    enabled: bool,
    last: Token,
}
impl Output {
    #[inline(always)]
    unsafe fn emit(&mut self, kind: u8, start: usize, end: usize, line: u32, col: usize) {
        let t = Token {
            start: start as u32,
            end: end as u32,
            line,
            col_kind: ((col as u32) << 8) | kind as u32,
        };
        self.last = t;
        if self.enabled {
            if !cfg!(feature = "no-output") && !(cfg!(feature = "no-ident-output") && kind == 1) {
                if cfg!(feature = "wide-store") {
                    // [inferred] Store is explicitly unaligned: the ABI promises
                    // 4-byte record alignment, not 16-byte vector alignment.
                    use std::arch::aarch64::*;
                    vst1q_u32(
                        self.toks.add(self.ntok).cast(),
                        vld1q_u32((&t as *const Token).cast()),
                    );
                } else {
                    self.toks.add(self.ntok).write(t);
                }
            }
            self.ntok += 1;
        }
    }
}

const START: [u8; 256] = {
    let mut t = [0; 256];
    let mut i = 0u32;
    while i < 256 {
        let b = i as u8;
        t[i as usize] = if b.is_ascii_alphabetic() || b == b'_' {
            1
        } else if b.is_ascii_digit() {
            2
        } else {
            0
        };
        i += 1;
    }
    t
};
const PUNCT: [u8; 128] = {
    let mut t = [0; 128];
    let bytes = *b"(){}[],:?.=+-*/%<>!";
    let mut i = 0;
    while i < bytes.len() {
        t[bytes[i] as usize] = 23 + i as u8;
        i += 1;
    }
    t
};
#[inline(always)]
unsafe fn punctuation(src: *const u8, p: usize) -> (u8, usize) {
    let a = *src.add(p);
    let b = *src.add(p + 1);
    if cfg!(feature = "lookup-punct") {
        const EQ: [u8; 128] = {
            let mut t = [0; 128];
            t[b'=' as usize] = 16;
            t[b'!' as usize] = 17;
            t[b'<' as usize] = 18;
            t[b'>' as usize] = 19;
            t
        };
        let eq = if b == b'=' { EQ[(a & 127) as usize] } else { 0 };
        let other = match (a, b) {
            (b'&', b'&') => 20,
            (b'|', b'|') => 21,
            (b'=', b'>') => 22,
            _ => 0,
        };
        let pair = eq | other;
        let single = if a < 128 { PUNCT[a as usize] } else { 0 };
        return (
            if pair != 0 { pair } else { single },
            p + 1 + usize::from(pair != 0),
        );
    }
    let pair = match (a, b) {
        (b'=', b'=') => 16,
        (b'!', b'=') => 17,
        (b'<', b'=') => 18,
        (b'>', b'=') => 19,
        (b'&', b'&') => 20,
        (b'|', b'|') => 21,
        (b'=', b'>') => 22,
        _ => 0,
    };
    if pair != 0 {
        (pair, p + 2)
    } else {
        (
            if a < 128 {
                *PUNCT.get_unchecked(a as usize)
            } else {
                0
            },
            p + 1,
        )
    }
}
#[inline]
unsafe fn vendor(
    src: *const u8,
    masks: *const scan::Block,
    ends: *const scan::End,
    p: usize,
    end: usize,
) -> Option<usize> {
    let rest = std::slice::from_raw_parts(src.add(p), end - p);
    let len = if rest.starts_with(b"-webkit-") {
        8
    } else if rest.starts_with(b"-apple-") || rest.starts_with(b"-exact-") {
        7
    } else {
        return None;
    };
    if !scan::letter(*src.add(p + len)) {
        return None;
    }
    let q = scan::ident(src, masks, ends, p + len);
    let tail = scan::spaces(src, masks, ends, q);
    (*src.add(tail) == b'=' && *src.add(tail + 1) != b'=').then_some(q)
}
#[inline]
unsafe fn number(src: *const u8, masks: *const scan::Block, p: usize) -> Result<usize, u32> {
    let mut q = scan::decimal(src, masks, p + 1);
    if *src.add(q) == b'.' && scan::digit(*src.add(q + 1)) {
        q = scan::decimal(src, masks, q + 2);
    }
    if matches!(*src.add(q), b'e' | b'E') {
        let mut e = q + 1;
        if matches!(*src.add(e), b'+' | b'-') {
            e += 1;
        }
        let digits = e;
        e = scan::decimal(src, masks, e);
        if e > digits {
            q = e;
            // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — integer refusal inside lex
            if lexer_common::number_overflows(std::slice::from_raw_parts(src.add(p), q - p)) {
                return Err(3);
            }
        }
    }
    Ok(q)
}
#[cold]
unsafe fn template(src: *const u8, p: usize, end: usize, frames: *mut u32) -> Result<usize, u32> {
    let mut len = 1;
    frames.write(0);
    let mut q = p + 1;
    while q < end {
        let b = *src.add(q);
        if b == b'\\' {
            q += 2;
            continue;
        }
        let frame = frames.add(len - 1);
        if *frame == 0 {
            if b == b'`' {
                len -= 1;
                if len == 0 {
                    return Ok(q + 1);
                }
            } else if b == b'$' && *src.add(q + 1) == b'{' {
                frames.add(len).write(1);
                len += 1;
                q += 1;
            }
        } else {
            match b {
                b'{' => *frame += 1,
                b'}' => {
                    *frame -= 1;
                    if *frame == 0 {
                        len -= 1;
                    }
                }
                b'`' => {
                    frames.add(len).write(0);
                    len += 1;
                }
                b'"' => {
                    q += 1;
                    while q < end && *src.add(q) != b'"' {
                        q += if *src.add(q) == b'\\' { 2 } else { 1 };
                    }
                    if q >= end {
                        return Err(6);
                    }
                }
                _ => {}
            }
        }
        q += 1;
    }
    Err(6)
}
#[inline(always)]
unsafe fn scan_token(
    src: *const u8,
    masks: *const scan::Block,
    ends: *const scan::End,
    cache: *const CachedScan,
    p: usize,
    end: usize,
    frames: *mut u32,
) -> Result<(u8, usize), u32> {
    let b = *src.add(p);
    let cached = (cfg!(feature = "ablate-quoted") && b == b'"')
        || (cfg!(feature = "ablate-template") && b == b'`')
        || (cfg!(feature = "ablate-number") && scan::digit(b))
        || (cfg!(feature = "ablate-punct")
            && b < 128
            && !scan::letter(b)
            && !scan::digit(b)
            && !matches!(b, b'_' | b'"' | b'`' | b'#' | b' ' | b'\t' | b'\n' | b'-'));
    if cached {
        let cached = *cache.add(p);
        assert!(cached.kind != 0, "prepare_input must precompute this token");
        if cached.kind & 0x80000000 != 0 {
            return Err(cached.kind & 0x7fffffff);
        }
        return Ok((cached.kind as u8, cached.end as usize));
    }
    scan_token_real(src, masks, ends, p, end, frames)
}
#[inline(always)]
unsafe fn scan_token_real(
    src: *const u8,
    masks: *const scan::Block,
    ends: *const scan::End,
    p: usize,
    end: usize,
    frames: *mut u32,
) -> Result<(u8, usize), u32> {
    let b = *src.add(p);
    let class = START[b as usize];
    let is_ident = if cfg!(feature = "dispatch-table") {
        class == 1
    } else {
        scan::letter(b) || b == b'_'
    };
    if is_ident {
        return Ok((1, scan::ident(src, masks, ends, p + 1)));
    }
    let is_number = if cfg!(feature = "dispatch-table") {
        class == 2
    } else {
        scan::digit(b)
    };
    if is_number {
        return number(src, masks, p).map(|q| (2, q));
    }
    match b {
        b'"' => return scan::quoted(src, masks, p + 1, end).map(|q| (3, q)),
        b'`' => return template(src, p, end, frames).map(|q| (4, q)),
        b'-' => {
            if let Some(q) = vendor(src, masks, ends, p, end) {
                return Ok((1, q));
            }
        }
        b'#' => {
            let mut q = p + 1;
            while (*src.add(q)).is_ascii_hexdigit() {
                q += 1;
            }
            let tail = *src.add(q);
            return if matches!(q - p - 1, 3 | 4 | 6 | 8)
                && !(scan::letter(tail) || scan::digit(tail) || matches!(tail, b'_' | b'-'))
            {
                Ok((5, q))
            } else {
                Err(7)
            };
        }
        _ => {}
    }
    let (k, q) = punctuation(src, p);
    if k == 0 {
        Err(7)
    } else {
        Ok((k, q))
    }
}
#[inline]
unsafe fn trim(src: *const u8, start: usize, mut end: usize) -> usize {
    while end > start {
        match *src.add(end - 1) {
            b' ' | b'\t' | b'\r' | 11 | 12 => end -= 1,
            128..=255 => {
                // [inferred] LF and all ASCII token boundaries are UTF-8
                // boundaries; the entry contract guarantees valid UTF-8.
                let text = std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                    src.add(start),
                    end - start,
                ));
                return start + text.trim_end().len();
            }
            _ => break,
        }
    }
    end
}

/// [inferred] Implements CONTRACT.md. Scratch must be prepared on this thread.
///
/// # Safety
/// [inferred] src is immutable valid UTF-8 of length n <= 16_777_214 plus
/// 64 readable LF bytes; outputs are disjoint/aligned, toks has at least
/// token_bound(n) slots and refs has 20. No live references alias output.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all state, stores and refusals are timed
pub unsafe fn lex(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    debug_assert!(tok_cap >= lexer_common::token_bound(n));
    if cfg!(feature = "classify-only") {
        std::hint::black_box(scan::classify(src, n));
        return LexOut {
            ntok: 0,
            nref: 0,
            consumed: n,
        };
    }
    SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        let arena = scratch
            .as_mut()
            .expect("call prepare(n) outside lex on this thread");
        assert!(
            arena.capacity >= n,
            "scratch too small; call prepare(n) outside lex"
        );
        arena.at = 0;
        let levels = arena.bump::<Level>(n + 1);
        let frames = arena.bump::<u32>(n + 1);
        let masks = if cfg!(feature = "block-masks") {
            let masks = arena.bump::<scan::Block>(n.div_ceil(16) + 1);
            scan::blocks(src, n, masks);
            masks
        } else {
            std::ptr::null_mut()
        };
        lex_core(
            src,
            n,
            toks,
            refs,
            levels,
            frames,
            masks,
            arena.ends.as_ptr(),
            arena.scans.as_ptr(),
        )
    })
}

unsafe fn lex_core(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    refs: *mut Refusal,
    levels: *mut Level,
    frames: *mut u32,
    masks: *const scan::Block,
    ends: *const scan::End,
    cache: *const CachedScan,
) -> LexOut {
    let mut out = Output {
        toks,
        ntok: 0,
        enabled: true,
        last: Token::default(),
    };
    let mut nref = 0;
    let mut count = 1;
    let mut epoch = 0;
    levels.write(Level { indent: 0, epoch });
    let mut depth = 0usize;
    let mut line = 0u32;
    let mut start = 0;
    let mut consumed = n;
    while start < n {
        line += 1;
        let raw_end = scan::newline(src, masks, ends, start).min(n);
        let next = (raw_end + 1).min(n);
        let end = trim(src, start, raw_end);
        let pos = scan::spaces(src, masks, ends, start).min(end);
        let indent = pos - start;
        if pos == end || (*src.add(pos) == b'/' && *src.add(pos + 1) == b'/') {
            start = next;
            continue;
        }
        if depth > 0 && indent == 0 && !cfg!(feature = "no-state") {
            let mut word = pos;
            while scan::letter(*src.add(word)) || scan::digit(*src.add(word)) {
                word += 1;
            }
            if matches!(
                std::slice::from_raw_parts(src.add(pos), word - pos),
                b"component" | b"font" | b"shape" | b"style" | b"fn" | b"test"
            ) {
                depth = 0;
                let t = out.last;
                out.emit(
                    6,
                    t.end as usize,
                    t.end as usize,
                    t.line,
                    (t.col_kind >> 8) as usize + (t.end - t.start) as usize,
                );
            }
        }
        let saved_depth = depth;
        let mut new_count = count;
        let mut push = false;
        let mut dirty = false;
        let mut refusal = 0;
        let mut at = start;
        if depth == 0 && !cfg!(feature = "no-state") {
            if std::slice::from_raw_parts(src.add(start), indent).contains(&b'\t') {
                refusal = 1;
            } else if indent > (*levels.add(count - 1)).indent as usize {
                push = true;
                out.emit(7, start, start, line, 1);
            } else if indent < (*levels.add(count - 1)).indent as usize {
                while indent < (*levels.add(new_count - 1)).indent as usize {
                    new_count -= 1;
                }
                let popped = count - new_count;
                let attrs = (*levels.add(new_count)).epoch == epoch;
                if popped == 1 && indent > (*levels.add(new_count - 1)).indent as usize && attrs {
                    push = true;
                } else {
                    for _ in 0..popped {
                        out.emit(8, start, start, line, 1);
                    }
                    dirty = true;
                    if indent != (*levels.add(new_count - 1)).indent as usize {
                        refusal = 2;
                    }
                }
            }
        }
        let mut p = pos;
        let mut kinds = [0; 2];
        let mut scanned = 0;
        while refusal == 0 && p < end {
            if matches!(*src.add(p), b' ' | b'\t') {
                p = scan::spaces(src, masks, ends, p).min(end);
                if p == end {
                    break;
                }
            }
            if *src.add(p) == b'/' && *src.add(p + 1) == b'/' {
                break;
            }
            if cfg!(feature = "hot-ident") && START[*src.add(p) as usize] == 1 {
                let q = scan::ident(src, masks, ends, p + 1);
                out.emit(1, p, q, line, p - start + 1);
                if scanned < 2 {
                    kinds[scanned] = 1;
                }
                scanned += 1;
                p = q;
                continue;
            }
            match scan_token(src, masks, ends, cache, p, end, frames) {
                Ok((kind, q)) => {
                    if !cfg!(feature = "no-state") {
                        match kind {
                            23 | 25 | 27 => depth += 1,
                            24 | 26 | 28 => depth = depth.saturating_sub(1),
                            _ => {}
                        }
                    }
                    out.emit(kind, p, q, line, p - start + 1);
                    if scanned < 2 {
                        kinds[scanned] = kind;
                    }
                    scanned += 1;
                    p = q;
                }
                Err(id) => {
                    refusal = id;
                    at = p;
                }
            }
        }
        if refusal != 0 {
            refs.add(nref).write(Refusal {
                id: refusal,
                line,
                col: (at - start + 1) as u32,
            });
            nref += 1;
            out.enabled = false;
            depth = if scanned != 0 { 0 } else { saved_depth };
            if nref == 20 {
                consumed = next;
                break;
            }
        } else {
            // [inferred] Deferring this commit removes the fresh arm's per-line
            // stack clone. Epoch equality is equivalent to clearing every
            // active level's attributes_only flag; no slot changes on refusal.
            count = new_count;
            if push {
                levels.add(count).write(Level {
                    indent: indent as u32,
                    epoch,
                });
                count += 1;
            }
            if dirty || kinds != [1, 33] {
                epoch += 1;
            }
            if depth == 0 {
                out.emit(6, end, end, line, end - start + 1);
            }
        }
        start = next;
    }
    if nref == 0 {
        for _ in 1..count {
            out.emit(8, n, n, line + 1, 1);
        }
        out.emit(9, n, n, line + 1, 1);
    }
    LexOut {
        ntok: out.ntok,
        nref,
        consumed,
    }
}
