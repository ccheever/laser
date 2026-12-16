//! Apple CoreText + CoreGraphics FFI backend for `exact-game-os-text`.
//!
//! Strictly session-scoped (`P12`: zero process-wide mutable state). Every Core
//! Foundation / Core Text / Core Graphics object returned by a Create or Copy
//! function is immediately wrapped in an RAII [`OwnedCf`] handle that calls
//! `CFRelease` on drop.
#![allow(non_upper_case_globals)]

use super::k;
use exact_gpu_painter::{ExglGlyph, ExglLine, ExglRun, GlyphBitmap, GlyphFormat};
use std::ffi::c_void;
use std::ptr::NonNull;

type CFIndex = isize;
type CFTypeRef = *const c_void;
type CGFloat = f64;
type CGGlyph = u16;
type CTFontOrientation = u32;
type CTFontSymbolicTraits = u32;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CFRange {
    location: CFIndex,
    length: CFIndex,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CGPoint {
    x: CGFloat,
    y: CGFloat,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CGSize {
    width: CGFloat,
    height: CGFloat,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;

    fn CFRetain(cf: CFTypeRef) -> CFTypeRef;
    fn CFRelease(cf: CFTypeRef);
    fn CFStringCreateWithCharacters(
        alloc: CFTypeRef,
        chars: *const u16,
        num_chars: CFIndex,
    ) -> CFTypeRef;
    fn CFStringGetLength(string: CFTypeRef) -> CFIndex;
    fn CFStringGetCString(
        string: CFTypeRef,
        buffer: *mut u8,
        buffer_size: CFIndex,
        encoding: u32,
    ) -> u8;
    fn CFDictionaryCreate(
        alloc: CFTypeRef,
        keys: *const CFTypeRef,
        values: *const CFTypeRef,
        num_values: CFIndex,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> CFTypeRef;
    fn CFDictionaryGetValue(dict: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
    fn CFArrayGetCount(array: CFTypeRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(array: CFTypeRef, idx: CFIndex) -> CFTypeRef;
    fn CFAttributedStringCreate(
        alloc: CFTypeRef,
        string: CFTypeRef,
        attributes: CFTypeRef,
    ) -> CFTypeRef;
}

#[link(name = "CoreText", kind = "framework")]
extern "C" {
    static kCTFontAttributeName: CFTypeRef;

    fn CTFontCreateUIFontForLanguage(ui_type: u32, size: CGFloat, language: CFTypeRef)
        -> CFTypeRef;
    fn CTFontCreateCopyWithAttributes(
        font: CFTypeRef,
        size: CGFloat,
        matrix: *const c_void,
        attributes: CFTypeRef,
    ) -> CFTypeRef;
    fn CTFontCopyPostScriptName(font: CFTypeRef) -> CFTypeRef;
    fn CTFontGetSize(font: CFTypeRef) -> CGFloat;
    fn CTFontGetSymbolicTraits(font: CFTypeRef) -> CTFontSymbolicTraits;
    fn CTFontGetBoundingRectsForGlyphs(
        font: CFTypeRef,
        orientation: CTFontOrientation,
        glyphs: *const CGGlyph,
        bounding_rects: *mut CGRect,
        count: CFIndex,
    ) -> CGRect;
    fn CTFontDrawGlyphs(
        font: CFTypeRef,
        glyphs: *const CGGlyph,
        positions: *const CGPoint,
        count: usize,
        context: CFTypeRef,
    );
    fn CTLineCreateWithAttributedString(attr_string: CFTypeRef) -> CFTypeRef;
    fn CTLineGetTypographicBounds(
        line: CFTypeRef,
        ascent: *mut CGFloat,
        descent: *mut CGFloat,
        leading: *mut CGFloat,
    ) -> f64;
    fn CTLineGetGlyphRuns(line: CFTypeRef) -> CFTypeRef;
    fn CTRunGetGlyphCount(run: CFTypeRef) -> CFIndex;
    fn CTRunGetAttributes(run: CFTypeRef) -> CFTypeRef;
    fn CTRunGetGlyphs(run: CFTypeRef, range: CFRange, buffer: *mut CGGlyph);
    fn CTRunGetPositions(run: CFTypeRef, range: CFRange, buffer: *mut CGPoint);
    fn CTRunGetAdvances(run: CFTypeRef, range: CFRange, buffer: *mut CGSize);
    fn CTRunGetStringIndices(run: CFTypeRef, range: CFRange, buffer: *mut CFIndex);
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGColorSpaceCreateDeviceGray() -> CFTypeRef;
    fn CGColorSpaceCreateDeviceRGB() -> CFTypeRef;
    fn CGBitmapContextCreate(
        data: *mut c_void,
        width: usize,
        height: usize,
        bits_per_component: usize,
        bytes_per_row: usize,
        space: CFTypeRef,
        bitmap_info: u32,
    ) -> CFTypeRef;
    fn CGContextSetAllowsAntialiasing(c: CFTypeRef, allows: bool);
    fn CGContextSetShouldAntialias(c: CFTypeRef, should: bool);
    fn CGContextSetAllowsFontSmoothing(c: CFTypeRef, allows: bool);
    fn CGContextSetShouldSmoothFonts(c: CFTypeRef, should: bool);
    fn CGContextSetGrayFillColor(c: CFTypeRef, gray: CGFloat, alpha: CGFloat);
    fn CGContextSetRGBFillColor(
        c: CFTypeRef,
        red: CGFloat,
        green: CGFloat,
        blue: CGFloat,
        alpha: CGFloat,
    );
}

/// RAII wrapper for any owned Core Foundation / Core Text / Core Graphics object.
struct OwnedCf(NonNull<c_void>);

impl OwnedCf {
    fn own(ptr: CFTypeRef) -> Option<Self> {
        NonNull::new(ptr.cast_mut()).map(Self)
    }

    fn as_ptr(&self) -> CFTypeRef {
        self.0.as_ptr().cast_const()
    }
}

impl Drop for OwnedCf {
    fn drop(&mut self) {
        // SAFETY: `OwnedCf` holds exactly one owned retain count on a live CF object and releases it once.
        unsafe { CFRelease(self.0.as_ptr().cast_const()) };
    }
}

// The generated types own all metadata. Only opaque, retained objects
// occupy slots in the host, in the order chosen by got_apple_face.
pub struct AppleCoreText {
    book: k::GotAppleBook,
    rows: Vec<k::GotAppleFace>,
    names: Vec<u8>,
    fonts: Vec<Option<OwnedCf>>,
    spaces: [OwnedCf; 2],
}

impl AppleCoreText {
    pub fn new() -> Self {
        let mut book = k::GotAppleBook::default();
        let n = k::got_apple_face(&mut book, &mut [], &mut [], &[], 0, 0, 0, 0.).unwrap() as usize;
        // SAFETY: Create returns owned references.
        let spaces = unsafe {
            [
                OwnedCf::own(CGColorSpaceCreateDeviceGray()).expect("CGColorSpaceGray"),
                OwnedCf::own(CGColorSpaceCreateDeviceRGB()).expect("CGColorSpaceRGB"),
            ]
        };
        Self {
            book,
            rows: vec![Default::default(); n],
            names: vec![],
            fonts: (0..n).map(|_| None).collect(),
            spaces,
        }
    }

    pub fn face_count(&self) -> usize {
        self.book.count as usize
    }

    pub fn face_name(&self, slot: u32) -> Option<&str> {
        let span = k::got_apple_info(&self.rows, self.book.count, slot).unwrap();
        let bytes = self
            .names
            .get((span >> 32) as usize..)?
            .get(..span as u32 as usize)?;
        Some(std::str::from_utf8(bytes).unwrap())
    }

    // SAFETY: font is live under its parent run or the owned base reference.
    unsafe fn name(font: CFTypeRef) -> Vec<u8> {
        let Some(name) = OwnedCf::own(CTFontCopyPostScriptName(font)) else {
            return vec![];
        };
        let n = k::got_apple_space(CFStringGetLength(name.as_ptr()) as i64, u32::MAX, 0).unwrap();
        let mut buf = vec![0; n as usize];
        if CFStringGetCString(name.as_ptr(), buf.as_mut_ptr(), n as isize, 0x0800_0100) == 0 {
            buf.clear();
        }
        buf
    }

    unsafe fn intern(&mut self, font: CFTypeRef, size: f32) {
        let raw = Self::name(font);
        let points = CTFontGetSize(font);
        let capacity =
            k::got_apple_space(0, raw.len().try_into().unwrap(), self.book.used).unwrap();
        self.names.resize(capacity as usize, 0);
        let mut op = k::got_apple_face(
            &mut self.book,
            &mut self.rows,
            &mut self.names,
            &raw,
            1,
            0,
            size.to_bits(),
            points,
        )
        .unwrap();
        if op == 1 {
            op = k::got_apple_face(
                &mut self.book,
                &mut self.rows,
                &mut self.names,
                &[],
                2,
                CTFontGetSymbolicTraits(font),
                0,
                0.,
            )
            .unwrap();
        }
        if op == 2 {
            let owned = OwnedCf::own(CFRetain(font));
            k::got_apple_face(
                &mut self.book,
                &mut self.rows,
                &mut self.names,
                &[],
                3,
                owned.is_some().into(),
                0,
                0.,
            )
            .unwrap();
            if owned.is_some() {
                self.fonts[self.book.slot as usize] = owned
            }
        }
    }

    pub fn shape_line(
        &mut self,
        text: &str,
        size: f32,
        bold: bool,
        color: u32,
        deco: u8,
    ) -> ExglLine {
        let mut s = k::GotAppleLine::default();
        let mut op = k::got_apple_step(
            &mut s,
            0,
            bold.into(),
            size.to_bits(),
            color,
            deco.into(),
            0.,
            0.,
            0.,
            0.,
        )
        .unwrap();
        let mut output = ExglLine::default();
        let mut offsets = vec![];
        let null = std::ptr::null();
        let (mut base, mut string, mut attrs, mut attributed, mut line) =
            (None, None, None, None, None);
        let (mut runs, mut run, mut dict, mut font) = (null, null, null, null);
        // SAFETY: each Create result lives until after the final use of
        // all dependent borrows. K requests a dependent call only on
        // successful completion. The run array is borrowed from line.
        unsafe {
            loop {
                let (mut a, mut d, mut l, mut w) = (0., 0., 0., 0.);
                let reply = match op {
                    0 => break,
                    1 => {
                        base = OwnedCf::own(CTFontCreateUIFontForLanguage(
                            s.kind,
                            s.size.into(),
                            null,
                        ));
                        base.is_some().into()
                    }
                    2 => {
                        let mut u = vec![0; text.len()];
                        offsets.resize(text.len() + 1, 0);
                        let n = k::got_apple_text(text.as_bytes(), &mut u, &mut offsets).unwrap()
                            as usize;
                        offsets.truncate(n + 1);
                        let units: Vec<u16> = u[..n].iter().map(|&v| v as u16).collect();
                        string = OwnedCf::own(CFStringCreateWithCharacters(
                            null,
                            units.as_ptr(),
                            n as isize,
                        ));
                        string.is_some().into()
                    }
                    3 => {
                        attrs = OwnedCf::own(CFDictionaryCreate(
                            null,
                            &kCTFontAttributeName,
                            &base.as_ref().unwrap().as_ptr(),
                            1,
                            &raw const kCFTypeDictionaryKeyCallBacks,
                            &raw const kCFTypeDictionaryValueCallBacks,
                        ));
                        attrs.is_some().into()
                    }
                    4 => {
                        attributed = OwnedCf::own(CFAttributedStringCreate(
                            null,
                            string.as_ref().unwrap().as_ptr(),
                            attrs.as_ref().unwrap().as_ptr(),
                        ));
                        attributed.is_some().into()
                    }
                    5 => {
                        line = OwnedCf::own(CTLineCreateWithAttributedString(
                            attributed.as_ref().unwrap().as_ptr(),
                        ));
                        line.is_some().into()
                    }
                    6 => {
                        let ptr = line.as_ref().unwrap().as_ptr();
                        w = CTLineGetTypographicBounds(ptr, &mut a, &mut d, &mut l);
                        runs = CTLineGetGlyphRuns(ptr);
                        (!runs.is_null()).into()
                    }
                    7 => CFArrayGetCount(runs) as i64,
                    8 => {
                        run = CFArrayGetValueAtIndex(runs, s.cursor as isize);
                        (!run.is_null()).into()
                    }
                    9 => CTRunGetGlyphCount(run) as i64,
                    10 => {
                        dict = CTRunGetAttributes(run);
                        (!dict.is_null()).into()
                    }
                    11 => {
                        font = CFDictionaryGetValue(dict, kCTFontAttributeName);
                        (!font.is_null()).into()
                    }
                    12 => {
                        self.intern(font, s.size);
                        self.book.color.into()
                    }
                    13 => {
                        self.intern(base.as_ref().unwrap().as_ptr(), s.size);
                        self.book.color.into()
                    }
                    14 => {
                        output.runs.push(self.read_run(run, &s, &offsets));
                        0
                    }
                    _ => unreachable!(),
                };
                op = k::got_apple_step(
                    &mut s,
                    op,
                    reply,
                    size.to_bits(),
                    color,
                    deco.into(),
                    a,
                    d,
                    l,
                    w,
                )
                .unwrap();
            }
        }
        output.baseline = s.baseline;
        output.height = s.height;
        output.used = s.used;
        output
    }

    unsafe fn read_run(&self, run: CFTypeRef, s: &k::GotAppleLine, offsets: &[u32]) -> ExglRun {
        let n = s.glyphs as usize;
        let mut gids = vec![0; n];
        let mut pos = vec![CGPoint::default(); n];
        let mut widths = vec![CGSize::default(); n];
        let mut indices = vec![0isize; n];
        // SAFETY: a zero range copies exactly CTRunGetGlyphCount items.
        let all = CFRange::default();
        CTRunGetGlyphs(run, all, gids.as_mut_ptr());
        CTRunGetPositions(run, all, pos.as_mut_ptr());
        CTRunGetAdvances(run, all, widths.as_mut_ptr());
        CTRunGetStringIndices(run, all, indices.as_mut_ptr());
        let indices: Vec<i64> = indices.into_iter().map(|i| i as i64).collect();
        let glyphs = gids
            .into_iter()
            .enumerate()
            .map(|(i, gid)| {
                let mut g = k::GotAppleGlyph::default();
                k::got_apple_glyph(
                    &mut g,
                    offsets,
                    &indices,
                    i as u32,
                    pos[i].x,
                    pos[i].y,
                    widths[i].width,
                )
                .unwrap();
                ExglGlyph {
                    gid,
                    x: g.x,
                    y: g.y,
                    advance: g.advance,
                    source_start: g.start,
                    source_end: g.end,
                }
            })
            .collect();
        ExglRun {
            face_index: self.book.slot,
            size_bits: self.book.size,
            color_rgba: s.color,
            decorations: s.deco as u8,
            glyphs,
        }
    }

    pub fn rasterize(&mut self, slot: u32, gid: u16, bits: u32) -> Option<GlyphBitmap> {
        let mut dst = k::GotAppleBitmap::default();
        let step = |dst: &mut k::GotAppleBitmap, op, ok, r: CGRect| {
            k::got_apple_raster(
                dst,
                &self.rows,
                self.book.count,
                slot,
                bits,
                op,
                ok,
                r.origin.x,
                r.origin.y,
                r.size.width,
                r.size.height,
            )
            .unwrap()
        };
        let empty = CGRect::default();
        if step(&mut dst, 0, true, empty) == 0 {
            return None;
        }
        let original = self.fonts[slot as usize].as_ref().unwrap().as_ptr();
        // SAFETY: original and any requested copy live for the entire draw.
        // The context borrows a zeroed allocation until immediately after
        // CTFontDrawGlyphs, with dimensions supplied by got_apple_raster.
        unsafe {
            let mut current = empty;
            current.origin.x = CTFontGetSize(original);
            let mut copy = None;
            if step(&mut dst, 1, true, current) == 2 {
                copy = OwnedCf::own(CTFontCreateCopyWithAttributes(
                    original,
                    f32::from_bits(bits).into(),
                    std::ptr::null(),
                    std::ptr::null(),
                ));
                step(&mut dst, 2, copy.is_some(), empty);
            }
            let font = match dst.resized {
                0 => original,
                _ => copy.as_ref().unwrap().as_ptr(),
            };
            let mut rect = empty;
            CTFontGetBoundingRectsForGlyphs(font, 0, &gid, &mut rect, 1);
            match step(&mut dst, 3, true, rect) {
                0 => return None,
                4 => (),
                6 => panic!("glyph bounds overflow"),
                _ => unreachable!(),
            }
            let mut pixels = vec![0; (dst.stride * dst.height) as usize];
            let ctx = OwnedCf::own(CGBitmapContextCreate(
                pixels.as_mut_ptr().cast(),
                dst.width as usize,
                dst.height as usize,
                8,
                dst.stride as usize,
                self.spaces[dst.color as usize].as_ptr(),
                dst.color,
            ));
            if step(&mut dst, 4, ctx.is_some(), empty) == 0 {
                return None;
            }
            let ctx = ctx.unwrap();
            let c = ctx.as_ptr();
            CGContextSetAllowsAntialiasing(c, true);
            CGContextSetShouldAntialias(c, true);
            CGContextSetAllowsFontSmoothing(c, false);
            CGContextSetShouldSmoothFonts(c, false);
            let format = match dst.color {
                1 => {
                    CGContextSetRGBFillColor(c, 1., 1., 1., 1.);
                    GlyphFormat::Rgba8
                }
                _ => {
                    CGContextSetGrayFillColor(c, 1., 1.);
                    GlyphFormat::Alpha8
                }
            };
            CTFontDrawGlyphs(
                font,
                &gid,
                &CGPoint {
                    x: dst.draw_x,
                    y: dst.draw_y,
                },
                1,
                c,
            );
            drop(ctx);
            Some(GlyphBitmap {
                width: dst.width,
                height: dst.height,
                bearing_x: dst.bearing_x as i16,
                bearing_y: dst.bearing_y as i16,
                format,
                pixels,
            })
        }
    }
}
