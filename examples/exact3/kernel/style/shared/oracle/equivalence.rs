use exact_kernel_style::{
    style::{symbols::SymbolPalette, FontFeatures, FontVariations, TextShadow},
    svg::{DashArray, MarkerRef, Paint, PaintFallback, PaintOrder},
    Color, ColorValue as C, Dimension as D, InheritedStyle, LineHeight as L, RowValue as R,
    StyleId as Id, StyleProps,
};
#[derive(Default)]
struct Fields(Vec<(u8, u64)>);
impl Fields {
    fn word(&mut self, x: u32) {
        self.0.push((0, x.into()))
    }
    fn float(&mut self, x: f32) {
        self.0.push((1, x.to_bits().into()))
    }
    fn text(&mut self, s: &str) {
        self.word(s.len() as u32);
        for b in s.bytes() {
            self.word(b.into())
        }
    }
    fn color(&mut self, c: C) {
        match c {
            C::Fixed(x) => {
                self.word(0);
                self.word(x.0)
            }
            C::LightDark(x, y) => {
                self.word(1);
                self.word(x.0);
                self.word(y.0)
            }
            C::Role(x) => {
                self.word(2);
                self.word(x.into())
            }
            C::Platform(x) => {
                self.word(3);
                self.word(x.into())
            }
            C::Wide(x) => {
                self.word(4);
                self.word(x.into())
            }
            C::Moving(v, x) => {
                self.word(5);
                for p in v {
                    self.word(p as u32)
                }
                self.word(x.into())
            }
            C::Profiled(x) => {
                self.word(6);
                self.word(x.into())
            }
        }
    }
    fn project(mut self, row: R) {
        let tag = match row {
            R::LineHeight(l) => {
                match l {
                    L::Normal => self.word(0),
                    L::Number(x) => {
                        self.word(1);
                        self.float(x)
                    }
                    L::Length(x) => {
                        self.word(2);
                        self.float(x)
                    }
                }
                0
            }
            R::Paint(p) => {
                match p {
                    Paint::None => self.word(0),
                    Paint::CurrentColor => self.word(1),
                    Paint::Color(c) => {
                        self.word(2);
                        self.color(*c)
                    }
                    Paint::Url(s, fb) => {
                        self.word(3);
                        self.text(s);
                        match fb {
                            PaintFallback::Default => self.word(0),
                            PaintFallback::None => self.word(1),
                            PaintFallback::CurrentColor => self.word(2),
                            PaintFallback::Color(c) => {
                                self.word(3);
                                self.color(*c)
                            }
                        }
                    }
                }
                11
            }
            R::DashArray(a) => {
                self.word(a.0.len() as u32);
                for &x in &a.0 {
                    self.float(x)
                }
                12
            }
            R::PaintOrder(p) => {
                for x in p.0 {
                    self.word(x.into())
                }
                15
            }
            R::Marker(m) => {
                self.word(m.0.is_some() as u32);
                if let Some(s) = &m.0 {
                    self.text(s)
                }
                16
            }
            R::TextShadow(t) => {
                self.word(t.shadow().is_some() as u32);
                if let Some(x) = t.shadow() {
                    self.word(x.color.is_some() as u32);
                    if let Some(c) = x.color {
                        self.color(c)
                    }
                    self.float(x.offset.x);
                    self.float(x.offset.y);
                    self.float(x.blur)
                }
                21
            }
            R::FontVariations(v) => {
                self.word(v.axes().len() as u32);
                for &(t, x) in v.axes() {
                    self.word(t);
                    self.float(x)
                }
                22
            }
            R::FontFeatures(v) => {
                self.word(v.features().len() as u32);
                for &(t, x) in v.features() {
                    self.word(t);
                    self.word(x)
                }
                23
            }
            R::SymbolPalette(v) => {
                self.word(v.0.len() as u32);
                for &c in &v.0 {
                    self.color(c)
                }
                27
            }
            R::Dimension(d) => {
                match d {
                    D::Auto => self.word(0),
                    D::Points(x) => {
                        self.word(2);
                        self.float(x)
                    }
                    D::Percent(x) => {
                        self.word(3);
                        self.float(x)
                    }
                    D::Calc(x, y) => {
                        self.word(4);
                        self.float(x);
                        self.float(y)
                    }
                    _ => unreachable!(),
                }
                28
            }
            R::ColorValue(c) => {
                self.color(c);
                30
            }
            R::Enum(s) => {
                assert!(matches!(s, "auto" | "currentcolor"));
                self.word((s == "auto") as u32);
                32
            }
            _ => unreachable!(),
        };
        print!("{tag:02x}{:02x}", self.0.len());
        for (t, x) in self.0 {
            print!("{t:02x}");
            for b in x.to_le_bytes() {
                print!("{b:02x}")
            }
        }
    }
}
fn variant(alt: bool) -> StyleProps {
    let mut s = StyleProps::default();
    let n = if alt { 7 } else { 5 };
    let x = n as f32;
    let c = C::Fixed(Color(0x0a123400 + n));
    s.caret_color = Some(c);
    s.line_height = L::Number(if alt { -0.0 } else { 0.0 });
    s.text_color = C::LightDark(Color(0xff), Color(n));
    s.fill = Paint::Url("é".into(), PaintFallback::Color(c));
    s.stroke = Paint::Color(C::Role(n as u8));
    s.stroke_dasharray = DashArray(vec![1., -0., x]);
    s.paint_order = PaintOrder(if alt { [2, 0, 1] } else { [2, 1, 0] });
    s.marker_start = MarkerRef(Some(if alt { "#a" } else { "#b" }.into()));
    s.marker_mid = MarkerRef(Some(if alt { "" } else { "x" }.into()));
    s.marker_end = MarkerRef(Some("same".into()));
    s.accent_color = Some(C::Platform(n as u16));
    s.text_shadow = TextShadow::parse(if alt {
        "1px 2px 4px red"
    } else {
        "1px 2px 3px red"
    })
    .unwrap();
    s.text_stroke_color = Some(c);
    s.symbol_palette = SymbolPalette(vec![C::Fixed(Color(0)), c]);
    s.font_variation_settings =
        FontVariations::parse(if alt { "'wght' 550" } else { "'wght' 450" }).unwrap();
    s.font_feature_settings =
        FontFeatures::parse(if alt { "'liga' off" } else { "'liga' on" }).unwrap();
    s.local_inset_top = D::Points(x);
    s.local_inset_right = if alt { D::Percent(4.) } else { D::Points(4.) };
    s.local_inset_bottom = D::Calc(0., if alt { -0. } else { 0. });
    s.local_inset_left = D::Points(f32::NAN);
    s
}
fn main() {
    let base = StyleProps::default();
    let a = variant(false);
    let b = variant(true);
    for (case, (x, y)) in [(&base, &a), (&a, &b), (&a, &a), (&b, &base)]
        .into_iter()
        .enumerate()
    {
        let delta = InheritedStyle::new(x).changed_mask(&InheritedStyle::new(y));
        for (i, id) in [
            Id::CaretColor,
            Id::LineHeight,
            Id::TextColor,
            Id::Fill,
            Id::Stroke,
            Id::StrokeDasharray,
            Id::PaintOrder,
            Id::MarkerStart,
            Id::MarkerMid,
            Id::MarkerEnd,
            Id::AccentColor,
            Id::TextShadow,
            Id::TextStrokeColor,
            Id::SymbolPalette,
            Id::FontVariationSettings,
            Id::FontFeatureSettings,
            Id::LocalInsetTop,
            Id::LocalInsetRight,
            Id::LocalInsetBottom,
            Id::LocalInsetLeft,
        ]
        .into_iter()
        .enumerate()
        {
            let (l, r) = (x.get(id), y.get(id));
            assert_eq!(l != r, delta.has(id));
            print!(
                "{case:02x}{i:02x}{:02x}{:02x}",
                id.bit(),
                u8::from(delta.has(id))
            );
            Fields::default().project(l);
            Fields::default().project(r);
            println!();
        }
    }
}
