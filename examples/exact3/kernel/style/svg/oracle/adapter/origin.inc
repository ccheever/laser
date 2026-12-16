impl Default for TransformOrigin {
    fn default() -> Self {
        let c = laser_style::ks_transform_origin_default().unwrap();
        Self {
            x: super::bridge::axis(c),
            y: super::bridge::axis(c),
        }
    }
}

impl TransformOrigin {
    pub const SVG: Self = Self {
        x: Dimension::Points(f32::from_bits(SVG_ZERO_BITS)),
        y: Dimension::Points(f32::from_bits(SVG_ZERO_BITS)),
    };
    pub fn parse(css: &str) -> Option<Self> {
        super::bridge::origin(css)
    }
    pub fn css(&self) -> String {
        use super::bridge::{pack, render};
        render(|dst| laser_style::ks_svg_origin_css(pack(&self.x).0, pack(&self.y).0, dst).unwrap())
    }
    pub fn is_finite(&self) -> bool {
        use super::length::project;
        laser_style::ks_svg_origin_snapshot(laser_style::KsTransformOrigin{x:0,y:1},&[project(Some(&self.x)),project(Some(&self.y))])
            .unwrap()
    }
    pub fn centred(&self) -> bool {
        use super::bridge::pack;
        laser_style::ks_transform_origin_centred(pack(&self.x).0, pack(&self.y).0).unwrap()
    }
    pub fn resolve(&self, width: f32, height: f32) -> (f32, f32) {
        super::bridge::point(self, (0., 0., width, height), false)
    }
    pub fn point(&self, reference: (f32, f32, f32, f32)) -> (f32, f32) {
        super::bridge::point(self, reference, true)
    }
}
