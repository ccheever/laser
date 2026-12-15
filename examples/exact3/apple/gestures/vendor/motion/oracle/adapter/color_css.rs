//! Transport process-wide linkage and return K's pixel and text buffers.
use laser_motion as k;
use std::sync::atomic::{AtomicU32, Ordering};

// DECLARATIONS

static LINKS: AtomicU32 = AtomicU32::new(0);
pub(crate) fn links() -> u32 {
    LINKS.load(Ordering::Acquire)
}

/// Enable wide forms in this process.
pub fn link_wide() {
    loop {
        let old = links();
        let next = k::motion_color_css_link_wide(old).unwrap();
        if next == old {
            return;
        }
        let _ = LINKS.compare_exchange(old, next, Ordering::AcqRel, Ordering::Acquire);
    }
}
impl Rgba {
    /// Opaque black.
    pub const BLACK: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 1.,
    };
    fn to_k(self) -> k::MotionRgba {
        let Self { r, g, b, a } = self;
        k::MotionRgba { r, g, b, a }
    }
    /// The four list operands.
    pub fn operands(self) -> [f64; 4] {
        let k::MotionFour { x, y, z, w } = k::motion_rgba_operands(self.to_k()).unwrap();
        [x, y, z, w]
    }
    /// CSS canvas spelling.
    pub fn serialize(self) -> String {
        let mut buf = [0; 400];
        let w = k::motion_rgba_serialize(self.to_k(), &mut buf).unwrap();
        assert_eq!(w.status, 0);
        String::from_utf8(buf[..w.end as usize].to_vec()).unwrap()
    }
}
/// Canvas alpha spelling.
pub fn alpha_text(a: f64) -> String {
    let mut buf = [0; 400];
    let w = k::motion_color_css_alpha_text(a, &mut buf).unwrap();
    assert_eq!(w.status, 0);
    String::from_utf8(buf[..w.end as usize].to_vec()).unwrap()
}
fn decode(code: u32, rgba: [f64; 4], text: &[u8]) -> Option<Parsed> {
    let [r, g, b, a] = rgba;
    let c = Rgba {
        r: r as u8,
        g: g as u8,
        b: b as u8,
        a,
    };
    match code & 255 {
        0 => None,
        1 => Some(Parsed::Color(c)),
        2 => Some(Parsed::Wide(
            c,
            String::from_utf8(text[..(code >> 8) as usize].to_vec()).unwrap(),
        )),
        3 => Some(Parsed::Current),
        _ => unreachable!(),
    }
}
/// Parse canvas color.
pub fn parse(input: &str) -> Option<Parsed> {
    let mut rgba = [0.; 4];
    let mut text = [0; 256];
    let code = k::motion_color_css_parse(input.as_bytes(), links(), &mut rgba, &mut text).unwrap();
    decode(code, rgba, &text)
}
/// Parse before the final canvas alpha quantization.
pub fn parse_exact(input: &str) -> Option<Parsed> {
    let mut rgba = [0.; 4];
    let mut text = [0; 256];
    let code =
        k::motion_color_css_parse_exact(input.as_bytes(), links(), &mut rgba, &mut text).unwrap();
    decode(code, rgba, &text)
}
