//! Preserve the public fields. Transport authored binary32 components by value.
use laser_style as k;

/// An optional auto keyword and an optional authored width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AspectRatio {
    /// Whether auto was given.
    pub auto: bool,
    /// The authored pair.
    pub ratio: Option<[f32; 2]>,
}

impl Default for AspectRatio {
    fn default() -> Self {
        Self::unpack(k::ks_aspect_ratio_default().unwrap())
    }
}

impl AspectRatio {
    fn unpack(v: k::KsAspectRatio) -> Self {
        Self {
            auto: v.flags & 1 != 0,
            ratio: (v.flags & 2 != 0)
                .then_some([f32::from_bits(v.widthBits), f32::from_bits(v.heightBits)]),
        }
    }

    fn pack(&self) -> k::KsAspectRatio {
        let [w, h] = self.ratio.unwrap_or_default();
        k::KsAspectRatio {
            flags: self.auto as u32 | ((self.ratio.is_some() as u32) << 1),
            widthBits: w.to_bits(),
            heightBits: h.to_bits(),
        }
    }

    /// Parse CSS.
    pub fn parse(css: &str) -> Option<Self> {
        let v = k::ks_aspect_ratio_parse(css.as_bytes()).unwrap();
        (v.flags != 0).then(|| Self::unpack(v))
    }

    /// Canonical CSS.
    pub fn css(&self) -> String {
        let mut dst = vec![0; 128];
        let n = k::ks_aspect_ratio_css(self.pack(), &mut dst).unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        String::from_utf8(dst).unwrap()
    }

    /// Finite positive preferred ratio when present.
    pub fn preferred(&self) -> Option<f32> {
        let bits = k::ks_aspect_ratio_preferred(self.pack()).unwrap();
        (bits != 0).then(|| f32::from_bits(bits))
    }

    /// Whether the natural ratio takes precedence.
    pub fn defers_to_natural(&self) -> bool {
        k::ks_aspect_ratio_defers_to_natural(self.pack()).unwrap()
    }

    /// Whether sizing uses the content box.
    pub fn content_box(&self) -> bool {
        k::ks_aspect_ratio_content_box(self.pack()).unwrap()
    }
}
