/// CSS colours for the canvas recorder.
pub mod color {
    pub use exact_motion::color::css::{Parsed, Rgba};
    use port_canvas::ffi;
    use std::sync::atomic::{AtomicBool, Ordering};
    static WIDE: AtomicBool = AtomicBool::new(false);
    /// Enable wide colour parsing.
    pub fn link_wide() {
        WIDE.store(true, Ordering::Release);
    }
    pub(crate) fn linked() -> bool { WIDE.load(Ordering::Acquire) }
    fn read(s: &str, exact: bool) -> Option<Parsed> {
        let mut rgba = [0.; 4];
        let mut text = [0; 256];
        let result = ffi::canvas_parse_color(
            s.as_bytes(),
            WIDE.load(Ordering::Acquire),
            exact,
            &mut rgba,
            &mut text,
        )
        .unwrap();
        let c = Rgba {
            r: rgba[0] as u8,
            g: rgba[1] as u8,
            b: rgba[2] as u8,
            a: rgba[3],
        };
        match result as u32 {
            0 => None,
            1 => Some(Parsed::Color(c)),
            2 => Some(Parsed::Wide(
                c,
                String::from_utf8(text[..(result >> 32) as usize].to_vec()).unwrap(),
            )),
            3 => Some(Parsed::Current),
            _ => unreachable!(),
        }
    }
    /// Canvas colour.
    pub fn parse(s: &str) -> Option<Parsed> {
        read(s, false)
    }
    /// Colour before alpha quantization.
    pub fn parse_exact(s: &str) -> Option<Parsed> {
        read(s, true)
    }
    /// Alpha byte as a decimal.
    pub fn alpha_text(alpha: f64) -> String {
        let mut buf = [0; 5];
        let n = ffi::canvas_alpha(alpha, &mut buf).unwrap();
        String::from_utf8(buf[..n as usize].to_vec()).unwrap()
    }
    pub(crate) fn serialize(c: &Rgba) -> String {
        let rgb = u32::from_be_bytes([0, c.r, c.g, c.b]);
        let mut buf = [0; 32];
        let n = ffi::canvas_serialize_color(rgb, c.a, &mut buf).unwrap();
        String::from_utf8(buf[..n as usize].to_vec()).unwrap()
    }
}
