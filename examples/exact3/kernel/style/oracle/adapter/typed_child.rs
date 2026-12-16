// Borrow the original active fields for one K comparison. These transport
// buffers contain no equality flags or digest of the source objects.
mod typed_child {
    use crate::{
        style::{symbols::SymbolPalette, FontFeatures, FontVariations, TextShadow},
        svg::{DashArray, MarkerRef, Paint, PaintFallback, PaintOrder},
        ColorValue, Dimension, LineHeight, RowValue, Vec2,
    };
    use laser_style::KsRowValue;

    #[derive(Default)]
    pub(super) struct Loan(Vec<u64>);
    impl Loan {
        fn word(&mut self, v: u32) {
            self.0.extend([0, u64::from(v)]);
        }
        fn float(&mut self, x: f32) {
            self.0.extend([1, u64::from(x.to_bits())]);
        }
        fn text(&mut self, s: &str) {
            self.0.extend([0, s.len() as u64]);
            for b in s.bytes() {
                self.word(b.into());
            }
        }
    }
    pub(super) trait Child {
        const TAG: u32;
        fn project(&self, fields: &mut Loan);
        fn bits(&self) -> u64 {
            0
        }
    }
    impl Child for f64 {
        const TAG: u32 = 29;
        fn project(&self, _: &mut Loan) {}
        fn bits(&self) -> u64 {
            self.to_bits()
        }
    }
    impl Child for Vec2 {
        const TAG: u32 = 31;
        fn project(&self, _: &mut Loan) {}
        fn bits(&self) -> u64 {
            u64::from(self.x.to_bits()) | u64::from(self.y.to_bits()) << 32
        }
    }
    impl Child for ColorValue {
        const TAG: u32 = 30;
        fn project(&self, f: &mut Loan) {
            match *self {
                Self::Fixed(c) => {
                    f.word(0);
                    f.word(c.0)
                }
                Self::LightDark(a, b) => {
                    f.word(1);
                    f.word(a.0);
                    f.word(b.0)
                }
                Self::Role(v) => {
                    f.word(2);
                    f.word(v.into())
                }
                Self::Platform(v) => {
                    f.word(3);
                    f.word(v.into())
                }
                Self::Wide(v) => {
                    f.word(4);
                    f.word(v.into())
                }
                Self::Moving(v, x) => {
                    f.word(5);
                    for c in v {
                        f.word(c as u32)
                    }
                    f.word(x.into())
                }
                Self::Profiled(v) => {
                    f.word(6);
                    f.word(v.into())
                }
            }
        }
    }
    impl Child for Option<ColorValue> {
        const TAG: u32 = 30;
        fn project(&self, f: &mut Loan) {
            f.word(self.is_some() as u32);
            if let Some(c) = self {
                c.project(f)
            }
        }
    }
    impl Child for LineHeight {
        const TAG: u32 = 0;
        fn project(&self, f: &mut Loan) {
            match *self {
                Self::Normal => f.word(0),
                Self::Number(x) => {
                    f.word(1);
                    f.float(x)
                }
                Self::Length(x) => {
                    f.word(2);
                    f.float(x)
                }
            }
        }
    }
    impl Child for Paint {
        const TAG: u32 = 11;
        fn project(&self, f: &mut Loan) {
            match self {
                Self::None => f.word(0),
                Self::CurrentColor => f.word(1),
                Self::Color(c) => {
                    f.word(2);
                    c.project(f)
                }
                Self::Url(key, fb) => {
                    f.word(3);
                    f.text(key);
                    match fb {
                        PaintFallback::Default => f.word(0),
                        PaintFallback::None => f.word(1),
                        PaintFallback::CurrentColor => f.word(2),
                        PaintFallback::Color(c) => {
                            f.word(3);
                            c.project(f)
                        }
                    }
                }
            }
        }
    }
    impl Child for DashArray {
        const TAG: u32 = 12;
        fn project(&self, f: &mut Loan) {
            f.0.extend([0, self.0.len() as u64]);
            for &x in &self.0 {
                f.float(x)
            }
        }
    }
    impl Child for PaintOrder {
        const TAG: u32 = 15;
        fn project(&self, f: &mut Loan) {
            for x in self.0 {
                f.word(x.into())
            }
        }
    }
    impl Child for MarkerRef {
        const TAG: u32 = 16;
        fn project(&self, f: &mut Loan) {
            f.word(self.0.is_some() as u32);
            if let Some(s) = &self.0 {
                f.text(s)
            }
        }
    }
    impl Child for TextShadow {
        const TAG: u32 = 21;
        fn project(&self, f: &mut Loan) {
            let shadow = self.shadow();
            f.word(shadow.is_some() as u32);
            if let Some(x) = shadow {
                x.color.project(f);
                f.float(x.offset.x);
                f.float(x.offset.y);
                f.float(x.blur)
            }
        }
    }
    impl Child for FontVariations {
        const TAG: u32 = 22;
        fn project(&self, f: &mut Loan) {
            f.word(self.axes().len() as u32);
            for &(tag, v) in self.axes() {
                f.word(tag);
                f.float(v)
            }
        }
    }
    impl Child for FontFeatures {
        const TAG: u32 = 23;
        fn project(&self, f: &mut Loan) {
            f.word(self.features().len() as u32);
            for &(tag, v) in self.features() {
                f.word(tag);
                f.word(v)
            }
        }
    }
    impl Child for SymbolPalette {
        const TAG: u32 = 27;
        fn project(&self, f: &mut Loan) {
            f.0.extend([0, self.0.len() as u64]);
            for c in &self.0 {
                c.project(f)
            }
        }
    }
    impl Child for Dimension {
        const TAG: u32 = 28;
        fn project(&self, f: &mut Loan) {
            match self {
                Self::Auto => f.word(0),
                Self::Intrinsic(s) => {
                    f.word(1);
                    f.word(*s as u32)
                }
                Self::Points(n) => {
                    f.word(2);
                    f.float(*n)
                }
                Self::Percent(n) => {
                    f.word(3);
                    f.float(*n)
                }
                Self::Calc(a, b) => {
                    f.word(4);
                    f.float(*a);
                    f.float(*b)
                }
                Self::Env(edge, n) => {
                    f.word(5);
                    f.word(*edge as u32);
                    f.float(*n)
                }
                Self::Region(kind, edge, n) => {
                    f.word(6);
                    f.word(*kind as u32);
                    f.word(*edge as u32);
                    f.float(*n)
                }
                Self::Segment(kind, x, y, n) => {
                    f.word(7);
                    f.word(*kind as u32);
                    f.word((*x).into());
                    f.word((*y).into());
                    f.float(*n)
                }
                Self::Viewport(unit, n) => {
                    f.word(8);
                    f.word(*unit as u32);
                    f.float(*n)
                }
                Self::Compare(c) => {
                    f.word(9);
                    f.0.extend([3, c.identity() as u64])
                }
            }
        }
    }
    pub(super) fn different<T: Child>(x: &T, y: &T) -> bool {
        let (mut a, mut b) = (Loan::default(), Loan::default());
        x.project(&mut a);
        y.project(&mut b);
        let row = |value: &T| KsRowValue {
            tag: T::TAG,
            payload: 0,
            bits: value.bits(),
        };
        let status =
            laser_style::ks_style_props_typed_equality(row(x), row(y), &a.0, &b.0).unwrap();
        assert!(status <= 1);
        status == 0
    }
    pub(super) fn row_changed(x: RowValue<'_>, y: RowValue<'_>) -> bool {
        use RowValue::*;
        match (&x, &y) {
            (Number(a), Number(b)) => different(a, b),
            (Vec2(a), Vec2(b)) => different(a, b),
            (Dimension(a), Dimension(b)) => different(a, b),
            (ColorValue(a), ColorValue(b)) => different(a, b),
            (LineHeight(a), LineHeight(b)) => different(a, b),
            (Paint(a), Paint(b)) => different(*a, *b),
            (DashArray(a), DashArray(b)) => different(*a, *b),
            (PaintOrder(a), PaintOrder(b)) => different(*a, *b),
            (Marker(a), Marker(b)) => different(*a, *b),
            (TextShadow(a), TextShadow(b)) => different(*a, *b),
            (FontFeatures(a), FontFeatures(b)) => different(*a, *b),
            (FontVariations(a), FontVariations(b)) => different(*a, *b),
            (SymbolPalette(a), SymbolPalette(b)) => different(*a, *b),
            _ => x != y,
        }
    }
}
