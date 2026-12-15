// Integration-only marshalling. All answers come from the generated bindings.
use num_k as k;
use std::fmt;

mod js;
#[cfg(test)]
mod piece_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_tests;
pub use js::{js, push_js};

pub mod date {
    include!("names.rs");
    pub fn civil(days: i64) -> (i64, u32, u32) {
        let d = num_k::num_civil(days).unwrap();
        (d.year, d.month, d.day)
    }
}

fn string(mut write: impl FnMut(&mut [u8]) -> Result<k::NumWrite, k::LaserError>) -> String {
    let mut buf = vec![0; 64];
    let mut w = write(&mut buf).unwrap();
    if w.status == 1 {
        buf.resize(u32::try_from(w.needed).unwrap() as usize, 0);
        w = write(&mut buf).unwrap();
    }
    assert_eq!(w.status, 0);
    buf.truncate(w.end as usize);
    String::from_utf8(buf).unwrap()
}

#[derive(Clone, PartialEq, Eq)]
pub struct ParseFloatError(u32);
impl std::error::Error for ParseFloatError {}
impl fmt::Display for ParseFloatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let align = match f.align() {
            Some(fmt::Alignment::Right) => 1,
            Some(fmt::Alignment::Center) => 2,
            _ => 0,
        };
        let width = f.width().unwrap_or(0) as u32;
        let precision = f.precision().unwrap_or(u32::MAX as usize) as u32;
        let fill = f.fill() as u32;
        f.write_str(&string(|buf| {
            k::num_error(buf, self.0, 0, width, precision, align, fill)
        }))
    }
}
impl fmt::Debug for ParseFloatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let style = if f.alternate() { 2 } else { 1 };
        f.write_str(&string(|buf| k::num_error(buf, self.0, style, 0, 0, 0, 32)))
    }
}

fn bits(v: k::NumDecimal) -> Result<u64, ParseFloatError> {
    if v.status == 0 {
        Ok(v.bits)
    } else {
        Err(ParseFloatError(v.status))
    }
}
pub fn parse_f64(s: &str) -> Result<f64, ParseFloatError> {
    bits(k::num_parse_f64(s.as_bytes()).unwrap()).map(f64::from_bits)
}
pub fn parse_f32(s: &str) -> Result<f32, ParseFloatError> {
    bits(k::num_parse_f32(s.as_bytes()).unwrap()).map(|n| f32::from_bits(n as u32))
}
pub fn is_css_number(s: &str) -> bool {
    k::num_is_css_number(s.as_bytes()).unwrap()
}
pub fn css_f32(s: &str) -> Option<f32> {
    bits(k::num_css_f32(s.as_bytes()).unwrap())
        .ok()
        .map(|n| f32::from_bits(n as u32))
}
pub fn css_f64(s: &str) -> Option<f64> {
    bits(k::num_css_f64(s.as_bytes()).unwrap())
        .ok()
        .map(f64::from_bits)
}
pub fn css_percent(s: &str) -> Option<f64> {
    bits(k::num_css_percent(s.as_bytes()).unwrap())
        .ok()
        .map(f64::from_bits)
}
pub fn roundtrip_basis_points(v: f32) -> Option<i32> {
    let p = k::num_roundtrip_basis_points(v.to_bits()).unwrap();
    p.present.then_some(p.value)
}

macro_rules! wrapper {
    ($name:ident,$ty:ty,$mode:expr) => {
        #[derive(Clone, Copy)]
        pub struct $name(pub $ty);
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let pretty = f.alternate();
                f.write_str(&string(|buf| {
                    k::num_debug(buf, self.0.to_bits() as u64, $mode, 0, pretty)
                }))
            }
        }
    };
}
macro_rules! display {
    ($name:ident,$ty:ty,$mode:expr) => {
        wrapper!($name, $ty, $mode);
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&string(|buf| {
                    k::num_format(buf, self.0.to_bits() as u64, $mode, 0)
                }))
            }
        }
    };
}
display!(Shortest, f64, 0);
display!(Shortest32, f32, 1);
display!(Exponent, f64, 2);
wrapper!(ShortestDebug, f64, 4);
#[derive(Clone, Copy)]
pub struct Fixed(pub f64, pub usize);
impl fmt::Display for Fixed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let frac = u32::try_from(self.1).map_err(|_| fmt::Error)?;
        f.write_str(&string(|buf| k::num_format(buf, self.0.to_bits(), 3, frac)))
    }
}
impl fmt::Debug for Fixed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pretty = f.alternate();
        let frac = u32::try_from(self.1).map_err(|_| fmt::Error)?;
        f.write_str(&string(|buf| {
            k::num_debug(buf, self.0.to_bits(), 3, frac, pretty)
        }))
    }
}

// Descriptors for built-ins retain the original numerical payloads.
// An external Piece implementation supplies its own UTF-8 bytes.
pub trait Piece {
    fn push_to(&self, out: &mut String);
    #[doc(hidden)]
    fn descriptor(&self, blob: &mut String) -> [u64; 2] {
        let at = blob.len();
        self.push_to(blob);
        [0, ((at as u64) << 32) | ((blob.len() - at) as u64)]
    }
}
impl<T: Piece + ?Sized> Piece for &T {
    fn push_to(&self, out: &mut String) {
        (**self).push_to(out)
    }
    fn descriptor(&self, blob: &mut String) -> [u64; 2] {
        (**self).descriptor(blob)
    }
}
impl Piece for str {
    fn push_to(&self, out: &mut String) {
        out.push_str(&string(|buf| {
            k::num_piece(buf, 0, 0, self.len() as u64, self.as_bytes())
        }));
    }
}
impl Piece for String {
    fn push_to(&self, out: &mut String) {
        self.as_str().push_to(out)
    }
}
impl Piece for std::rc::Rc<str> {
    fn push_to(&self, out: &mut String) {
        (**self).push_to(out)
    }
}

macro_rules! scalar {
    ($tag:expr,$ty:ty,$convert:expr) => {
        impl Piece for $ty {
            fn descriptor(&self, _: &mut String) -> [u64; 2] {
                [$tag, ($convert)(*self)]
            }
            fn push_to(&self, out: &mut String) {
                out.push_str(&string(|buf| {
                    k::num_piece(buf, 0, $tag, ($convert)(*self), &[])
                }));
            }
        }
    };
}
macro_rules! integer {
    ($tag:expr,$($ty:ty),*)=>{$(scalar!($tag,$ty,|x:$ty|x as u64);)*}
}
integer!(1, char);
integer!(2, bool);
integer!(3, u8, u16, u32, u64, usize);
integer!(4, i32, i64, isize);
scalar!(5, Shortest, |x: Shortest| x.0.to_bits());
scalar!(6, Shortest32, |x: Shortest32| x.0.to_bits() as u64);

pub fn fill(template: &str, args: &[&dyn Piece]) -> String {
    let mut blob = String::new();
    let words: Vec<_> = args.iter().flat_map(|p| p.descriptor(&mut blob)).collect();
    string(|buf| k::num_fill(buf, template.as_bytes(), &words, blob.as_bytes()))
}
pub fn fill_into(out: &mut String, template: &str, args: &[&dyn Piece]) {
    let mut blob = String::new();
    let words: Vec<_> = args.iter().flat_map(|p| p.descriptor(&mut blob)).collect();
    out.push_str(&string(|buf| {
        k::num_fill_into(buf, 0, template.as_bytes(), &words, blob.as_bytes())
    }));
}
#[macro_export]
macro_rules! text {
    ($template:expr $(, $arg:expr)* $(,)?) => {
        $crate::fill($template, &[$(&$arg as &dyn $crate::Piece),*])
    };
}
#[macro_export]
macro_rules! push_text {
    ($out:expr, $template:expr $(, $arg:expr)* $(,)?) => {
        $crate::fill_into($out, $template, &[$(&$arg as &dyn $crate::Piece),*])
    };
}
