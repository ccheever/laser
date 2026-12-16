use crate::style::{Dimension, Env};
use crate::PropId;
use laser_style as k;

// PUBLIC_LITERALS

/// The grammar of a projected SVG length attribute.
#[derive(Debug, Clone, Copy)]
pub struct AttributeLength {
    /// Lists are admitted for text positioning.
    pub list: bool,
    /// Extra marker keywords.
    pub keywords: &'static [&'static str],
}
impl AttributeLength {
    /// Read the kernel schema entry.
    pub fn of(prop: PropId) -> Option<Self> {
        let (list, keywords): (bool, &'static [&'static str]) =
            match k::ks_svg_attribute_kind(prop as u32).unwrap() {
                0 => return None,
                1 => (false, &[]),
                2 => (true, &[]),
                3 => (false, &["left", "center", "right"]),
                5 => (false, &["top", "center", "bottom"]),
                _ => unreachable!(),
            };
        Some(Self { list, keywords })
    }
    /// Check the supplied bytes.
    pub fn accepts(self, text: &str) -> bool {
        super::bridge::attribute(self, text)
    }
}
/// An authored SVG length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    /// User units.
    Units(f32),
    /// Percent of the applicable basis.
    Percent(f32),
}
impl Length {
    /// Parse an SVG length.
    pub fn parse(text: &str) -> Option<Self> {
        super::bridge::length(text)
    }
    /// Resolve a length in user units.
    pub fn resolve(self, basis: f32) -> f32 {
        super::bridge::resolve(&self.dimension(), basis)
    }
    /// Project the length into a kernel dimension.
    pub fn dimension(self) -> Dimension {
        let (percent, n) = match self {
            Self::Units(v) => (false, v),
            Self::Percent(v) => (true, v),
        };
        let d = k::ks_svg_to_dimension(percent, n.to_bits()).unwrap();
        let v = f32::from_bits(d.aBits);
        match d.tag {
            2 => Dimension::Points(v),
            3 => Dimension::Percent(v),
            _ => unreachable!(),
        }
    }
}
/// Nearest SVG viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport<'a> {
    /// Window environment.
    pub env: &'a Env,
    /// User width.
    pub width: f32,
    /// User height.
    pub height: f32,
}
pub(super) fn project(d: Option<&Dimension>) -> k::KsDimension {
    let mut v = k::KsDimension::default();
    v.tag = match d {
        None | Some(Dimension::Auto) => 0,
        Some(Dimension::Intrinsic(_)) => 1,
        Some(Dimension::Points(n)) => {
            v.aBits = n.to_bits();
            2
        }
        Some(Dimension::Percent(n)) => {
            v.aBits = n.to_bits();
            3
        }
        Some(Dimension::Calc(p, n)) => {
            v.aBits = p.to_bits();
            v.bBits = n.to_bits();
            4
        }
        Some(Dimension::Env(.., n)) => {
            v.aBits = n.to_bits();
            5
        }
        Some(Dimension::Region(.., n)) => {
            v.aBits = n.to_bits();
            6
        }
        Some(Dimension::Segment(.., n)) => {
            v.aBits = n.to_bits();
            7
        }
        Some(Dimension::Viewport(.., n)) => {
            v.aBits = n.to_bits();
            8
        }
        Some(Dimension::Compare(_)) => 9,
    };
    v
}
impl Viewport<'_> {
    fn read(&self, mode: u32, mut d: Option<Dimension>, basis: f32, default: f32) -> Option<f32> {
        let mut stage = 0;
        let mut answer = 0;
        loop {
            let op = k::ks_svg_view(
                mode,
                stage,
                d.is_some(),
                self.width,
                self.height,
                basis,
                default,
                &project(d.as_ref()),
                answer,
            )
            .unwrap();
            let b = f32::from_bits(op as u32);
            match op >> 32 {
                0 => return None,
                1 => return Some(b),
                2 => {
                    d = Some(d.take().unwrap().resolve(self.env));
                    stage = 1;
                }
                3 => {
                    let Some(Dimension::Compare(c)) = d.as_ref() else {
                        unreachable!()
                    };
                    let (tree, ctx) = crate::style::calc::svg_projection(c, self.env, b);
                    let mut pool = k::KsComparisonPool::default();
                    let mut data = vec![0; tree.len() + 2];
                    let key = c.identity() as u64;
                    let need = k::ks_comparison_insert(&mut pool, &mut data, key, &tree).unwrap();
                    assert_eq!(need, data.len() as u64);
                    let mut stack = vec![0; tree.len() / 2];
                    let result =
                        k::ks_svg_shape_comparison(pool, &data, key, &ctx, &mut stack).unwrap();
                    if result >> 32 == 0 {
                        return None;
                    }
                    answer = result as u32;
                    stage = 2;
                }
                _ => unreachable!(),
            }
        }
    }
    /// Normalized diagonal.
    pub fn diagonal(&self) -> f32 {
        k::ks_svg_diagonal(self.width, self.height).unwrap()
    }
    /// Horizontal coordinate.
    pub fn x(&self, d: Dimension) -> f32 {
        self.read(0, Some(d), 0., 0.).unwrap()
    }
    /// Vertical coordinate.
    pub fn y(&self, d: Dimension) -> f32 {
        self.read(1, Some(d), 0., 0.).unwrap()
    }
    /// Radial coordinate.
    pub fn d(&self, d: Dimension) -> f32 {
        self.read(2, Some(d), 0., 0.).unwrap()
    }
    /// Optional coordinate with default fraction.
    #[doc(hidden)]
    pub fn coord(&self, d: Option<Dimension>, default: f32, basis: f32) -> f32 {
        self.read(3, d, basis, default).unwrap()
    }
    /// A dimension with the given basis, preserving absence.
    pub fn resolve(&self, d: Dimension, basis: f32) -> Option<f32> {
        self.read(4, Some(d), basis, 0.)
    }
}
/// Resolve a length prop.
pub fn prop(text: Option<&str>, basis: f32) -> f32 {
    k::ks_svg_prop(text.is_some(), text.unwrap_or_default().as_bytes(), basis).unwrap()
}
