// Transport only the Rust enum discriminant and borrowed payload.
impl Codec {
    fn ks_kind(&self) -> (u32, &str) {
        match self {
            Self::Dimension => (0, ""),
            Self::LineHeight => (1, ""),
            Self::F32 => (2, ""),
            Self::U8 => (3, ""),
            Self::U16 => (4, ""),
            Self::U32 => (5, ""),
            Self::I32 => (6, ""),
            Self::AutoI32 => (7, ""),
            Self::ColorValue => (8, ""),
            Self::KeywordColor(keyword) => (9, keyword),
            Self::Vec2 => (10, ""),
            Self::Tracks => (11, ""),
            Self::Placement => (12, ""),
            Self::Transitions => (13, ""),
            Self::Animations => (14, ""),
            Self::CssValue { variant, .. } => (15, variant),
            Self::Enum(name) => (16, name),
        }
    }
}
