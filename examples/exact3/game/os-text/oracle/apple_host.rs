// Script the foreign symbols only. Both backends call these same C
// signatures with opaque non-dereferenceable tokens. Record every call,
// including UTF-16 data, selected handles, context parameters and releases.
#![allow(non_snake_case, private_interfaces)]
use super::with;
use std::ffi::c_void;
type Ptr = *const c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Pair {
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    p: Pair,
    s: Pair,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    start: isize,
    len: isize,
}

#[export_name = "script_kCFTypeDictionaryKeyCallBacks"]
pub static KEYS: u8 = 0;
#[export_name = "script_kCFTypeDictionaryValueCallBacks"]
pub static VALUES: u8 = 0;
#[export_name = "script_kCTFontAttributeName"]
pub static ATTRIBUTE: usize = 5;

fn note(args: &[u64]) {
    with(|c| c.trace.extend_from_slice(args))
}
fn object(id: u32) -> Ptr {
    note(&[id.into()]);
    with(|c| {
        if c.fail == id {
            std::ptr::null()
        } else {
            id as Ptr
        }
    })
}
#[export_name = "script_CGColorSpaceCreateDeviceGray"]
pub extern "C" fn gray() -> Ptr {
    object(1)
}
#[export_name = "script_CGColorSpaceCreateDeviceRGB"]
pub extern "C" fn rgb() -> Ptr {
    object(2)
}
#[export_name = "script_CFRelease"]
pub extern "C" fn release(p: Ptr) {
    note(&[3, p as u64])
}
#[export_name = "script_CFRetain"]
pub extern "C" fn retain(p: Ptr) -> Ptr {
    if object(4).is_null() {
        return std::ptr::null();
    }
    note(&[p as u64]);
    p
}
#[export_name = "script_CTFontCreateUIFontForLanguage"]
pub extern "C" fn ui(kind: u32, size: f64, lang: Ptr) -> Ptr {
    note(&[kind.into(), size.to_bits(), lang as u64]);
    object(6)
}
#[export_name = "script_CFStringCreateWithCharacters"]
pub unsafe extern "C" fn string(_: Ptr, s: *const u16, n: isize) -> Ptr {
    note(&[n as u64]);
    with(|c| {
        c.trace.extend(
            std::slice::from_raw_parts(s, n as usize)
                .iter()
                .copied()
                .map(u64::from),
        )
    });
    object(7)
}
#[export_name = "script_CFDictionaryCreate"]
pub unsafe extern "C" fn dict(
    _: Ptr,
    key: *const Ptr,
    value: *const Ptr,
    n: isize,
    _: Ptr,
    _: Ptr,
) -> Ptr {
    note(&[*key as u64, *value as u64, n as u64]);
    object(8)
}
#[export_name = "script_CFAttributedStringCreate"]
pub extern "C" fn attr(_: Ptr, s: Ptr, d: Ptr) -> Ptr {
    note(&[s as u64, d as u64]);
    object(9)
}
#[export_name = "script_CTLineCreateWithAttributedString"]
pub extern "C" fn line(s: Ptr) -> Ptr {
    note(&[s as u64]);
    object(10)
}
#[export_name = "script_CTLineGetTypographicBounds"]
pub unsafe extern "C" fn bounds(p: Ptr, a: *mut f64, d: *mut f64, l: *mut f64) -> f64 {
    note(&[11, p as u64]);
    with(|c| {
        *a = c.f[0];
        *d = c.f[1];
        *l = c.f[2];
        c.f[3]
    })
}
#[export_name = "script_CTLineGetGlyphRuns"]
pub extern "C" fn runs(p: Ptr) -> Ptr {
    note(&[p as u64]);
    object(12)
}
#[export_name = "script_CFArrayGetCount"]
pub extern "C" fn count(p: Ptr) -> isize {
    note(&[13, p as u64]);
    with(|c| c.runs)
}
#[export_name = "script_CFArrayGetValueAtIndex"]
pub extern "C" fn at(p: Ptr, i: isize) -> Ptr {
    note(&[p as u64]);
    object(14 + i as u32)
}
#[export_name = "script_CTRunGetGlyphCount"]
pub extern "C" fn len(p: Ptr) -> isize {
    note(&[16, p as u64]);
    with(|c| c.n)
}
#[export_name = "script_CTRunGetAttributes"]
pub extern "C" fn attrs(p: Ptr) -> Ptr {
    note(&[p as u64]);
    object(17 + (p as u32 - 14))
}
#[export_name = "script_CFDictionaryGetValue"]
pub extern "C" fn font(d: Ptr, k: Ptr) -> Ptr {
    note(&[d as u64, k as u64]);
    object(19 + (d as u32 - 17))
}
#[export_name = "script_CTFontCopyPostScriptName"]
pub extern "C" fn name(p: Ptr) -> Ptr {
    note(&[p as u64]);
    object(if p as usize == 20 { 22 } else { 21 })
}
#[export_name = "script_CFStringGetLength"]
pub extern "C" fn units(p: Ptr) -> isize {
    note(&[23, p as u64]);
    with(|c| {
        if c.fail == 23 {
            -1
        } else {
            c.name(p as usize).len() as isize
        }
    })
}
#[export_name = "script_CFStringGetCString"]
pub unsafe extern "C" fn utf8(p: Ptr, b: *mut u8, n: isize, enc: u32) -> u8 {
    note(&[24, p as u64, n as u64, enc.into()]);
    with(|c| {
        if c.fail == 24 {
            return 0;
        }
        if c.fail == 25 {
            b.write_bytes(1, n as usize);
            return 1;
        }
        let v = c.name(p as usize);
        if v.len() >= n as usize {
            return 0;
        }
        b.copy_from_nonoverlapping(v.as_ptr(), v.len());
        *b.add(v.len()) = 0;
        1
    })
}
#[export_name = "script_CTFontGetSize"]
pub extern "C" fn size(p: Ptr) -> f64 {
    note(&[26, p as u64]);
    with(|c| c.f[4])
}
#[export_name = "script_CTFontGetSymbolicTraits"]
pub extern "C" fn traits(p: Ptr) -> u32 {
    note(&[27, p as u64]);
    with(|c| c.traits)
}
fn run(p: Ptr, r: Range, id: u64) {
    note(&[id, p as u64, r.start as u64, r.len as u64])
}
#[export_name = "script_CTRunGetGlyphs"]
pub unsafe extern "C" fn glyphs(p: Ptr, r: Range, g: *mut u16) {
    run(p, r, 28);
    with(|c| {
        for i in 0..c.n {
            *g.offset(i) = c.gid.wrapping_add(i as u16)
        }
    })
}
#[export_name = "script_CTRunGetPositions"]
pub unsafe extern "C" fn positions(p: Ptr, r: Range, g: *mut Pair) {
    run(p, r, 29);
    with(|c| {
        for i in 0..c.n {
            *g.offset(i) = Pair {
                x: c.f[5],
                y: c.f[6],
            }
        }
    })
}
#[export_name = "script_CTRunGetAdvances"]
pub unsafe extern "C" fn advances(p: Ptr, r: Range, g: *mut Pair) {
    run(p, r, 30);
    with(|c| {
        for i in 0..c.n {
            *g.offset(i) = Pair {
                x: c.f[7],
                y: c.f[8],
            }
        }
    })
}
#[export_name = "script_CTRunGetStringIndices"]
pub unsafe extern "C" fn indices(p: Ptr, r: Range, g: *mut isize) {
    run(p, r, 31);
    with(|c| g.copy_from_nonoverlapping(c.indices.as_ptr(), c.n as usize))
}
#[export_name = "script_CTFontCreateCopyWithAttributes"]
pub extern "C" fn copy(p: Ptr, size: f64, m: Ptr, a: Ptr) -> Ptr {
    note(&[p as u64, size.to_bits(), m as u64, a as u64]);
    object(32)
}
#[export_name = "script_CTFontGetBoundingRectsForGlyphs"]
pub unsafe extern "C" fn rect(p: Ptr, o: u32, g: *const u16, b: *mut Rect, n: isize) -> Rect {
    note(&[33, p as u64, o.into(), (*g).into(), n as u64]);
    *b = with(|c| Rect {
        p: Pair {
            x: c.f[9],
            y: c.f[10],
        },
        s: Pair {
            x: c.f[11],
            y: c.f[12],
        },
    });
    *b
}
#[export_name = "script_CGBitmapContextCreate"]
pub unsafe extern "C" fn context(
    b: *mut u8,
    w: usize,
    h: usize,
    bits: usize,
    stride: usize,
    space: Ptr,
    info: u32,
) -> Ptr {
    note(&[
        w as u64,
        h as u64,
        bits as u64,
        stride as u64,
        space as u64,
        info.into(),
    ]);
    // A deterministic pixel sentinel lets both callers verify buffer ownership.
    if stride * h >= 4 {
        b.copy_from_nonoverlapping([200, 90, 30, 255].as_ptr(), 4)
    }
    object(34)
}
#[export_name = "script_CGContextSetAllowsAntialiasing"]
pub extern "C" fn antialias(p: Ptr, v: bool) {
    note(&[35, p as u64, v.into()])
}
#[export_name = "script_CGContextSetShouldAntialias"]
pub extern "C" fn alias(p: Ptr, v: bool) {
    note(&[36, p as u64, v.into()])
}
#[export_name = "script_CGContextSetAllowsFontSmoothing"]
pub extern "C" fn smoothing(p: Ptr, v: bool) {
    note(&[37, p as u64, v.into()])
}
#[export_name = "script_CGContextSetShouldSmoothFonts"]
pub extern "C" fn smooth(p: Ptr, v: bool) {
    note(&[38, p as u64, v.into()])
}
#[export_name = "script_CGContextSetGrayFillColor"]
pub extern "C" fn fill_gray(p: Ptr, g: f64, a: f64) {
    note(&[39, p as u64, g.to_bits(), a.to_bits()])
}
#[export_name = "script_CGContextSetRGBFillColor"]
pub extern "C" fn fill_rgb(p: Ptr, r: f64, g: f64, b: f64, a: f64) {
    note(&[
        40,
        p as u64,
        r.to_bits(),
        g.to_bits(),
        b.to_bits(),
        a.to_bits(),
    ])
}
#[export_name = "script_CTFontDrawGlyphs"]
pub unsafe extern "C" fn draw(p: Ptr, g: *const u16, xy: *const Pair, n: usize, ctx: Ptr) {
    note(&[
        41,
        p as u64,
        (*g).into(),
        (*xy).x.to_bits(),
        (*xy).y.to_bits(),
        n as u64,
        ctx as u64,
    ])
}
