use exact_layout::*;
use gd_native::geo::ffi;

pub(crate) fn decode(tag: u32) -> AlignSelf {
    use AlignSelf::*;
    [Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline][tag as usize]
}

pub(crate) fn as_self(value: AlignItems) -> AlignSelf {
    decode(ffi::gd_as_self(value as u32).unwrap())
}

pub(crate) fn resolve_alignment(
    value: GridAlignment, fallback: AlignSelf, axis: usize, parent: Writing, child: Writing,
) -> (AlignSelf, bool) {
    let (tag, item, safe) = match value {
        GridAlignment::Standard(a) => (0, a, false),
        GridAlignment::Safe(a) => (1, a, false),
        GridAlignment::SelfStart { safe } => (2, AlignSelf::Auto, safe),
        GridAlignment::SelfEnd { safe } => (3, AlignSelf::Auto, safe),
        GridAlignment::Left { safe } => (4, AlignSelf::Auto, safe),
        GridAlignment::Right { safe } => (5, AlignSelf::Auto, safe),
    };
    let bits = ffi::gd_alignment_bits(tag, item as u32, safe as u32, fallback as u32,
        u32::try_from(axis).expect("grid axis overflow"), parent.mode as u32, parent.direction as u32, child.mode as u32,
        child.direction as u32).unwrap();
    (decode(bits & 255), bits >> 8 != 0)
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ContentAlign { Start, End, Center, Between, Around, Evenly, Stretch }

impl ContentAlign {
    fn decode(tag: u32) -> Self {
        use ContentAlign::*;
        [Start, End, Center, Between, Around, Evenly, Stretch][tag as usize]
    }
}

impl From<JustifyContent> for ContentAlign {
    fn from(v: JustifyContent) -> Self { Self::decode(ffi::gd_justify_content(v as u32).unwrap()) }
}

impl From<AlignContent> for ContentAlign {
    fn from(v: AlignContent) -> Self { Self::decode(ffi::gd_align_content(v as u32).unwrap()) }
}

pub(crate) fn content(tag: u32) -> ContentAlign { ContentAlign::decode(tag) }
