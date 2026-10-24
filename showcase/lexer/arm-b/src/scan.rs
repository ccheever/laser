//! [inferred] Padded byte scans; all callers start inside the true input.
use std::arch::aarch64::*;
#[derive(Clone, Copy, Default)]
pub(crate) struct End {
    pub ident: u32,
    pub space: u32,
    pub line: u32,
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Block {
    ident: u64,
    digit: u64,
    spaces: u64,
    special: u64,
    newline: u64,
}
pub(crate) unsafe fn blocks(src: *const u8, n: usize, blocks: *mut Block) {
    for i in 0..n.div_ceil(16) {
        let p = src.add(i * 16);
        let v = vld1q_u8(p);
        let ordinary = vorrq_u8(
            vorrq_u8(letters(v), digits(v)),
            vceqq_u8(v, vdupq_n_u8(b'_')),
        );
        let hyphen = vandq_u8(vceqq_u8(v, vdupq_n_u8(b'-')), letters(vld1q_u8(p.add(1))));
        let newline = vceqq_u8(v, vdupq_n_u8(b'\n'));
        blocks.add(i).write(Block {
            ident: mask(vorrq_u8(ordinary, hyphen)),
            digit: mask(digits(v)),
            spaces: mask(vorrq_u8(
                vceqq_u8(v, vdupq_n_u8(b' ')),
                vceqq_u8(v, vdupq_n_u8(b'\t')),
            )),
            special: mask(vorrq_u8(
                vorrq_u8(
                    vceqq_u8(v, vdupq_n_u8(b'"')),
                    vceqq_u8(v, vdupq_n_u8(b'\\')),
                ),
                newline,
            )),
            newline: mask(newline),
        });
    }
    // [inferred] A sentinel block makes scans starting at exactly n safe when
    // n is a multiple of 16 (e.g. exponent lookahead at end of input).
    blocks.add(n.div_ceil(16)).write(Block {
        ident: 0,
        digit: 0,
        spaces: 0,
        special: u64::MAX,
        newline: u64::MAX,
    });
}
#[inline(always)]
unsafe fn cached<const MODE: u8>(blocks: *const Block, mut p: usize) -> usize {
    loop {
        let b = &*blocks.add(p / 16);
        let bits = match MODE {
            0 => !b.ident,
            1 => !b.digit,
            2 => !b.spaces,
            3 => b.special,
            _ => b.newline,
        };
        let stop = bits >> ((p & 15) * 4);
        if stop != 0 {
            return p + stop.trailing_zeros() as usize / 4;
        }
        p = (p | 15) + 1;
    }
}

const IDENT: [bool; 256] = {
    let mut t = [false; 256];
    let mut i = 0u32;
    while i < 256 {
        let b = i as u8;
        t[i as usize] = b.is_ascii_alphanumeric() || b == b'_';
        i += 1;
    }
    t
};
#[inline(always)]
pub(crate) fn letter(b: u8) -> bool {
    (b | 32).wrapping_sub(b'a') < 26
}
#[inline(always)]
pub(crate) fn digit(b: u8) -> bool {
    b.wrapping_sub(b'0') < 10
}

// [inferred] Each comparison lane is 00 or ff. Narrowing adjacent lanes to
// nibbles preserves byte order; trailing_zeros/4 is the first matching byte.
#[inline(always)]
unsafe fn mask(v: uint8x16_t) -> u64 {
    vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(
        v,
    ))))
}
#[inline(always)]
unsafe fn letters(v: uint8x16_t) -> uint8x16_t {
    vcltq_u8(
        vsubq_u8(vorrq_u8(v, vdupq_n_u8(32)), vdupq_n_u8(b'a')),
        vdupq_n_u8(26),
    )
}
#[inline(always)]
unsafe fn digits(v: uint8x16_t) -> uint8x16_t {
    vcltq_u8(vsubq_u8(v, vdupq_n_u8(b'0')), vdupq_n_u8(10))
}

// [inferred] Safety for every scan: p is inside src[0..n], src has 64 LF
// padding bytes, and the accepted run cannot contain LF. A stopping load
// crosses n by at most 16 bytes; no loop can advance into padding.
#[inline(always)]
pub(crate) unsafe fn ident(
    src: *const u8,
    blocks: *const Block,
    ends: *const End,
    mut p: usize,
) -> usize {
    if cfg!(feature = "ablate-ident") && !ends.is_null() {
        return (*ends.add(p)).ident as usize;
    }
    if cfg!(feature = "block-masks") && !blocks.is_null() {
        return cached::<0>(blocks, p);
    }
    if cfg!(feature = "scalar") {
        while letter(*src.add(p))
            || digit(*src.add(p))
            || *src.add(p) == b'_'
            || (*src.add(p) == b'-' && letter(*src.add(p + 1)))
        {
            p += 1;
        }
        return p;
    }
    if cfg!(feature = "short-scalar")
        || cfg!(feature = "prefix-1")
        || cfg!(feature = "prefix-2")
        || cfg!(feature = "prefix-8")
    {
        let prefix = if cfg!(feature = "prefix-1") {
            1
        } else if cfg!(feature = "prefix-2") {
            2
        } else if cfg!(feature = "prefix-8") {
            8
        } else {
            4
        };
        for _ in 0..prefix {
            let b = *src.add(p);
            if (if cfg!(feature = "scalar-table") {
                IDENT[b as usize]
            } else {
                letter(b) || digit(b) || b == b'_'
            }) || (b == b'-' && letter(*src.add(p + 1)))
            {
                p += 1;
            } else {
                return p;
            }
        }
    }
    loop {
        let v = vld1q_u8(src.add(p));
        let ordinary = vorrq_u8(
            vorrq_u8(letters(v), digits(v)),
            vceqq_u8(v, vdupq_n_u8(b'_')),
        );
        if cfg!(feature = "hyphen-stop") {
            let stop = !mask(ordinary);
            if stop == 0 {
                p += 16;
                continue;
            }
            p += stop.trailing_zeros() as usize / 4;
            if *src.add(p) == b'-' && letter(*src.add(p + 1)) {
                p += 1;
                continue;
            }
            return p;
        }
        let hyphen = vandq_u8(
            vceqq_u8(v, vdupq_n_u8(b'-')),
            letters(vld1q_u8(src.add(p + 1))),
        );
        let stop = !mask(vorrq_u8(ordinary, hyphen));
        if stop != 0 {
            return p + stop.trailing_zeros() as usize / 4;
        }
        p += 16;
    }
}
#[inline(always)]
pub(crate) unsafe fn spaces(
    src: *const u8,
    blocks: *const Block,
    ends: *const End,
    mut p: usize,
) -> usize {
    if cfg!(feature = "ablate-space") && !ends.is_null() {
        return (*ends.add(p)).space as usize;
    }
    if cfg!(feature = "block-masks") && !blocks.is_null() {
        return cached::<2>(blocks, p);
    }
    if cfg!(feature = "scalar")
        || ((cfg!(feature = "short-scalar")
            || cfg!(feature = "prefix-1")
            || cfg!(feature = "prefix-2")
            || cfg!(feature = "prefix-8"))
            && !cfg!(feature = "vector-spaces"))
    {
        while matches!(*src.add(p), b' ' | b'\t') {
            p += 1;
        }
        return p;
    }
    loop {
        let v = vld1q_u8(src.add(p));
        let stop = !mask(vorrq_u8(
            vceqq_u8(v, vdupq_n_u8(b' ')),
            vceqq_u8(v, vdupq_n_u8(b'\t')),
        ));
        if stop != 0 {
            return p + stop.trailing_zeros() as usize / 4;
        }
        p += 16;
    }
}
#[inline(always)]
pub(crate) unsafe fn decimal(src: *const u8, blocks: *const Block, mut p: usize) -> usize {
    if cfg!(feature = "block-masks") && !blocks.is_null() {
        return cached::<1>(blocks, p);
    }
    if cfg!(feature = "scalar")
        || ((cfg!(feature = "short-scalar")
            || cfg!(feature = "prefix-1")
            || cfg!(feature = "prefix-2")
            || cfg!(feature = "prefix-8"))
            && !cfg!(feature = "vector-digits"))
    {
        while digit(*src.add(p)) {
            p += 1;
        }
        return p;
    }
    loop {
        let stop = !mask(digits(vld1q_u8(src.add(p))));
        if stop != 0 {
            return p + stop.trailing_zeros() as usize / 4;
        }
        p += 16;
    }
}
#[inline(always)]
pub(crate) unsafe fn newline(
    src: *const u8,
    blocks: *const Block,
    ends: *const End,
    mut p: usize,
) -> usize {
    if cfg!(feature = "ablate-line") && !ends.is_null() {
        return (*ends.add(p)).line as usize;
    }
    if cfg!(feature = "block-masks") && !blocks.is_null() {
        return cached::<4>(blocks, p);
    }
    if cfg!(feature = "scalar") {
        while *src.add(p) != b'\n' {
            p += 1;
        }
        return p;
    }
    if cfg!(feature = "paired-lines") {
        loop {
            let lo = mask(vceqq_u8(vld1q_u8(src.add(p)), vdupq_n_u8(b'\n')));
            let hi = mask(vceqq_u8(vld1q_u8(src.add(p + 16)), vdupq_n_u8(b'\n')));
            if lo | hi != 0 {
                return if lo != 0 {
                    p + lo.trailing_zeros() as usize / 4
                } else {
                    p + 16 + hi.trailing_zeros() as usize / 4
                };
            }
            p += 32;
        }
    }
    loop {
        let m = mask(vceqq_u8(vld1q_u8(src.add(p)), vdupq_n_u8(b'\n')));
        if m != 0 {
            return p + m.trailing_zeros() as usize / 4;
        }
        if cfg!(feature = "wide-lines") {
            for offset in [16, 32, 48] {
                let m = mask(vceqq_u8(vld1q_u8(src.add(p + offset)), vdupq_n_u8(b'\n')));
                if m != 0 {
                    return p + offset + m.trailing_zeros() as usize / 4;
                }
            }
            p += 64;
        } else {
            p += 16;
        }
    }
}
#[inline(always)]
pub(crate) unsafe fn quoted(
    src: *const u8,
    blocks: *const Block,
    mut p: usize,
    end: usize,
) -> Result<usize, u32> {
    loop {
        if cfg!(feature = "block-masks") && !blocks.is_null() {
            p = cached::<3>(blocks, p);
        } else if !cfg!(feature = "scalar") {
            let v = vld1q_u8(src.add(p));
            let special = vorrq_u8(
                vceqq_u8(v, vdupq_n_u8(b'"')),
                vorrq_u8(
                    vceqq_u8(v, vdupq_n_u8(b'\\')),
                    vceqq_u8(v, vdupq_n_u8(b'\n')),
                ),
            );
            let m = mask(special);
            if m == 0 {
                p += 16;
                if p < end {
                    continue;
                }
            } else {
                p += m.trailing_zeros() as usize / 4;
            }
        } else {
            while p < end && !matches!(*src.add(p), b'"' | b'\\') {
                p += 1;
            }
        }
        if p >= end {
            return Err(5);
        }
        match *src.add(p) {
            b'"' => return Ok(p + 1),
            b'\\' => {
                p += 1;
                if p >= end || !matches!(*src.add(p), b'n' | b't' | b'"' | b'\\' | b'`' | b'$') {
                    return Err(4);
                }
                p += 1;
            }
            _ => unreachable!(),
        }
    }
}

// [inferred] Synthetic six-class checksum, identical to the arm (a) profile
// pass. This visits each true byte once, unlike actual token/line scanning.
pub(crate) unsafe fn classify(src: *const u8, n: usize) -> usize {
    let mut sum = 0usize;
    let mut p = 0;
    while p + 16 <= n {
        let v = vld1q_u8(src.add(p));
        let id = vorrq_u8(
            vorrq_u8(letters(v), digits(v)),
            vceqq_u8(v, vdupq_n_u8(b'_')),
        );
        let ws = vorrq_u8(
            vceqq_u8(v, vdupq_n_u8(b' ')),
            vceqq_u8(v, vdupq_n_u8(b'\t')),
        );
        let quotes = vorrq_u8(vceqq_u8(v, vdupq_n_u8(b'"')), vceqq_u8(v, vdupq_n_u8(b'`')));
        let nl = vceqq_u8(v, vdupq_n_u8(b'\n'));
        let mut punct = vdupq_n_u8(0);
        for &b in b"(){}[],:?.=+-*/%<>!&|" {
            punct = vorrq_u8(punct, vceqq_u8(v, vdupq_n_u8(b)));
        }
        let flags = vorrq_u8(
            vorrq_u8(
                vandq_u8(id, vdupq_n_u8(1)),
                vandq_u8(digits(v), vdupq_n_u8(2)),
            ),
            vorrq_u8(
                vorrq_u8(vandq_u8(ws, vdupq_n_u8(4)), vandq_u8(quotes, vdupq_n_u8(8))),
                vorrq_u8(
                    vandq_u8(nl, vdupq_n_u8(16)),
                    vandq_u8(punct, vdupq_n_u8(32)),
                ),
            ),
        );
        sum = sum.wrapping_add(vaddlvq_u8(flags) as usize);
        p += 16;
    }
    while p < n {
        let b = *src.add(p);
        let flags = usize::from(b.is_ascii_alphanumeric() || b == b'_')
            | (usize::from(b.is_ascii_digit()) << 1)
            | (usize::from(matches!(b, b' ' | b'\t')) << 2)
            | (usize::from(matches!(b, b'"' | b'`')) << 3)
            | (usize::from(b == b'\n') << 4)
            | (usize::from(b"(){}[],:?.=+-*/%<>!&|".contains(&b)) << 5);
        sum = sum.wrapping_add(flags);
        p += 1;
    }
    sum
}

// [inferred] Sliding register masks survive token and physical-line boundaries.
// The slow line-end query copies this cursor so lookahead cannot evict the
// current token's masks. LF terminates every run, including in padding.
// @ref LLP 0002.003#36-benchmark-discipline — test reuse rather than a memory-backed whole-input prepass
#[derive(Clone, Copy)]
pub(crate) struct Window {
    base: usize,
    ident: u64,
    spaces: u64,
    lf: u64,
}
impl Window {
    #[inline(always)]
    pub(crate) fn new() -> Self {
        Self {
            base: usize::MAX,
            ident: 0,
            spaces: 0,
            lf: 0,
        }
    }
    #[inline(always)]
    unsafe fn at(&mut self, src: *const u8, p: usize) {
        let base = p & !15;
        if self.base != base {
            self.base = base;
            let v = vld1q_u8(src.add(base));
            let alpha = letters(v);
            let ordinary = vorrq_u8(vorrq_u8(alpha, digits(v)), vceqq_u8(v, vdupq_n_u8(b'_')));
            let alpha_mask = mask(alpha);
            let following =
                (alpha_mask >> 4) | (u64::from(letter(*src.add(base + 16))) * (15u64 << 60));
            self.ident = !(mask(ordinary) | (mask(vceqq_u8(v, vdupq_n_u8(b'-'))) & following));
            self.spaces = !mask(vorrq_u8(
                vceqq_u8(v, vdupq_n_u8(b' ')),
                vceqq_u8(v, vdupq_n_u8(b'\t')),
            ));
            self.lf = mask(vceqq_u8(v, vdupq_n_u8(b'\n')));
        }
    }
    #[inline(always)]
    unsafe fn run<const SPACE: bool>(&mut self, src: *const u8, mut p: usize) -> usize {
        loop {
            self.at(src, p);
            let stops = (if SPACE { self.spaces } else { self.ident }) >> ((p & 15) * 4);
            if stops != 0 {
                return p + stops.trailing_zeros() as usize / 4;
            }
            p = self.base + 16;
        }
    }
    #[inline(always)]
    pub(crate) unsafe fn line_head(&mut self, src: *const u8, p: usize) -> usize {
        self.at(src, p);
        let hits = self.lf >> ((p & 15) * 4);
        if hits != 0 {
            p + hits.trailing_zeros() as usize / 4
        } else {
            newline(src, std::ptr::null(), std::ptr::null(), self.base + 16)
        }
    }
    #[inline(always)]
    pub(crate) unsafe fn ident(&mut self, src: *const u8, p: usize) -> usize {
        self.run::<false>(src, p)
    }
    #[inline(always)]
    pub(crate) unsafe fn spaces(&mut self, src: *const u8, p: usize) -> usize {
        self.run::<true>(src, p)
    }
    #[inline(always)]
    pub(crate) unsafe fn newline(self, src: *const u8, mut p: usize) -> usize {
        let mut look = self;
        loop {
            look.at(src, p);
            let hits = look.lf >> ((p & 15) * 4);
            if hits != 0 {
                return p + hits.trailing_zeros() as usize / 4;
            }
            p = look.base + 16;
        }
    }
}
