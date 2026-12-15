// Only Rust layout, buffer ownership and ABI forwarding live here.
#[path = "color.rs"]
mod k;
include!("surface.rs");
include!("tables.rs");
use std::sync::OnceLock;

// Keep storage for the borrowed static lifetime. K returns the bytes
// and the live length on each call.
fn borrowed<const N: usize>(cell: &'static OnceLock<[u8; N]>, b: [u8; N], n: u32) -> &'static str {
    let storage = cell.get_or_init(|| b);
    assert_eq!(storage, &b);
    std::str::from_utf8(&storage[..n as usize]).unwrap()
}

fn pixel(p: k::ColorPixel) -> Rgba8 {
    let [_, r, g, b] = p.rgb.to_be_bytes();
    Rgba8 {
        r,
        g,
        b,
        a: p.alpha,
    }
}
fn packed(p: Rgba8) -> k::ColorPixel {
    k::ColorPixel {
        rgb: u32::from_be_bytes([0, p.r, p.g, p.b]),
        alpha: p.a,
    }
}
fn triple([x, y, z]: [f64; 3]) -> k::ColorTriple {
    k::ColorTriple { x, y, z }
}
fn unpack(v: k::ColorTriple) -> [f64; 3] {
    [v.x, v.y, v.z]
}
fn kw(w: &Wide) -> k::ColorWide {
    let [x, y, z] = w.c;
    let missing = w
        .missing
        .iter()
        .enumerate()
        .map(|(i, b)| (*b as u32) << i)
        .sum();
    k::ColorWide {
        x,
        y,
        z,
        space: w.space as u32,
        alpha: w.alpha,
        missing,
    }
}
fn text(mut buf: Vec<u8>, n: u32) -> String {
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}

pub fn parse(input: &str) -> Option<Parsed> {
    let p = k::color_parse(input.as_bytes()).unwrap();
    let w = Wide {
        space: SPACE[p.space as usize],
        c: [p.x, p.y, p.z],
        alpha: p.alpha,
        missing: [1, 2, 4, 8].map(|b| p.missing & b != 0),
    };
    match p.tag {
        0 => None,
        1 => Some(Parsed::Legacy(
            pixel(k::ColorPixel {
                rgb: p.rgb,
                alpha: p.alpha,
            }),
            w,
        )),
        2 => Some(Parsed::Wide(w)),
        3 => Some(Parsed::Current),
        _ => unreachable!(),
    }
}
pub fn refusal(input: &str) -> Option<&'static str> {
    let n = k::color_refusal(input.as_bytes(), &mut vec![0; input.len() + 8]).unwrap();
    static REASONS: [OnceLock<[u8; 256]>; 8] = [const { OnceLock::new() }; 8];
    (n != 0).then(|| {
        let mut b = [0; 256];
        let len = k::color_reason(n, &mut b).unwrap();
        borrowed(&REASONS[n as usize], b, len)
    })
}
pub fn parse_profiled(input: &str) -> Option<(String, Vec<f64>, f64)> {
    let mut name = vec![0; input.len()];
    let p = k::color_parse_profiled(input.as_bytes(), &mut name).unwrap();
    (p.count != 0).then(|| {
        (
            text(name, p.length),
            [p.x, p.y, p.z, p.w][..p.count as usize].to_vec(),
            p.alpha,
        )
    })
}
impl Space {
    pub fn name(self) -> &'static str {
        static NAMES: [OnceLock<[u8; 32]>; 18] = [const { OnceLock::new() }; 18];
        let mut b = [0; 32];
        let n = k::color_name(self as u32, &mut b).unwrap();
        borrowed(&NAMES[self as usize], b, n)
    }
    pub fn is_hdr(self) -> bool {
        k::color_is_hdr(self as u32).unwrap()
    }
}
impl Wide {
    pub fn new(space: Space, c: [f64; 3], alpha: f64) -> Self {
        let w = k::color_new(space as u32, &triple(c), alpha).unwrap();
        Self {
            space: SPACE[w.space as usize],
            c: [w.x, w.y, w.z],
            alpha: w.alpha,
            missing: [1, 2, 4, 8].map(|b| w.missing & b != 0),
        }
    }
    pub fn css(&self) -> String {
        let mut b = vec![0; 160];
        let n = k::color_css(&kw(self), &mut b).unwrap();
        text(b, n)
    }
    pub fn linear_srgb(&self) -> [f64; 3] {
        unpack(k::color_linear_srgb(&kw(self)).unwrap())
    }
    pub fn in_srgb(&self) -> bool {
        k::color_in_srgb(&kw(self)).unwrap()
    }
    pub fn srgb8(&self) -> Rgba8 {
        pixel(k::color_srgb8(&kw(self)).unwrap())
    }
    pub fn display_p3_8(&self) -> Rgba8 {
        pixel(k::color_display_p3_8(&kw(self)).unwrap())
    }
}
pub fn srgb8_to_p3(c: Rgba8) -> Rgba8 {
    pixel(k::color_srgb8_to_p3(packed(c)).unwrap())
}
pub fn p3_8_to_srgb(c: Rgba8) -> Rgba8 {
    pixel(k::color_p3_8_to_srgb(packed(c)).unwrap())
}
pub fn srgb_to_linear(c: f64) -> f64 {
    k::color_srgb_to_linear(c).unwrap()
}
pub fn linear_to_srgb(c: f64) -> f64 {
    k::color_linear_to_srgb(c).unwrap()
}
pub fn linear_to_oklab(v: [f64; 3]) -> [f64; 3] {
    unpack(k::color_linear_to_oklab(&triple(v)).unwrap())
}
pub fn rec2100_from_linear_srgb(space: Space, v: [f64; 3]) -> Option<[f64; 3]> {
    let p = k::color_rec2100_from_linear_srgb(space as u32, &triple(v)).unwrap();
    (p.valid != 0).then_some([p.x, p.y, p.z])
}
fn decode(tag: u32) -> MixSpace {
    MIXSPACE[k::color_mix_index(tag).unwrap() as usize]
}
impl MixSpace {
    pub fn own(self) -> Space {
        SPACE[k::color_mix_tag(self as u32).unwrap() as usize]
    }
    pub fn from_linear_srgb(self, v: [f64; 3]) -> [f64; 3] {
        unpack(k::color_from_linear_srgb(self.own() as u32, &triple(v)).unwrap())
    }
    pub fn to_linear_srgb(self, c: [f64; 3]) -> [f64; 3] {
        unpack(k::color_to_linear_srgb(self.own() as u32, &triple(c)).unwrap())
    }
}
impl Interpolation {
    fn encoded(self) -> k::ColorInterpolation {
        k::ColorInterpolation {
            space: self.space.own() as u32,
            hue: self.hue as u32,
        }
    }
    pub fn parse(words: &[&str]) -> Option<(Self, usize)> {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| words.get(i).unwrap_or(&"").as_bytes());
        let code = k::color_interpolation(a, b, c, d).unwrap();
        (code != 0).then(|| {
            (
                Self {
                    space: decode(code & 31),
                    hue: HUEMETHOD[((code >> 5) & 3) as usize],
                },
                (code >> 8) as usize,
            )
        })
    }
    pub fn css(self) -> String {
        let mut b = vec![0; 64];
        let n = k::color_interpolation_css(self.encoded(), &mut b).unwrap();
        text(b, n)
    }
}
pub fn hue_arc(h1: f64, h2: f64, method: HueMethod, written: bool) -> f64 {
    k::color_hue(h1, h2, method as u32, written).unwrap()
}
pub fn mix(a: &Wide, b: &Wide, t: f64, how: Interpolation) -> ([f64; 3], f64) {
    let p = k::color_mix(&kw(a), &kw(b), t, how.encoded()).unwrap();
    ([p.x, p.y, p.z], p.alpha)
}

#[cfg(test)]
mod mix {
    pub use super::MixSpace;
}
#[cfg(test)]
fn number(s: &str) -> Option<f64> {
    let p = k::color_number_probe(s.as_bytes()).unwrap();
    (p.status == 0).then(|| f64::from_bits(p.bits))
}
#[cfg(test)]
fn pq_nits(v: f64) -> f64 {
    k::color_pq_probe(v).unwrap()
}
#[cfg(test)]
mod tests;
