use crate::wire::*;
use exact_layout::*;

pub(crate) fn as_self(value: AlignItems) -> AlignSelf {
    align(
        call!(
            &[1, value as u32],
            [crate::ref_style::as_self(value) as u32]
        )[0],
    )
}

pub(crate) fn resolve_alignment(
    value: GridAlignment,
    fallback: AlignSelf,
    axis: usize,
    parent: Writing,
    child: Writing,
) -> (AlignSelf, bool) {
    let [t, a, s] = alignment(value);
    let src = [
        2,
        t,
        a,
        s,
        fallback as u32,
        axis_word(axis),
        parent.mode as u32,
        parent.direction as u32,
        child.mode as u32,
        child.direction as u32,
    ];
    let dst = call!(&src, {
        let (v, safe) = crate::ref_style::resolve_alignment(value, fallback, axis, parent, child);
        [v as u32, safe as u32]
    });
    (align(dst[0]), dst[1] != 0)
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ContentAlign {
    Start,
    End,
    Center,
    Between,
    Around,
    Evenly,
    Stretch,
}

pub(crate) fn content(tag: u32) -> ContentAlign {
    use ContentAlign::*;
    [Start, End, Center, Between, Around, Evenly, Stretch][tag as usize]
}

impl From<JustifyContent> for ContentAlign {
    fn from(v: JustifyContent) -> Self {
        content(
            call!(
                &[3, v as u32],
                [crate::ref_style::ContentAlign::from(v) as u32]
            )[0],
        )
    }
}
impl From<AlignContent> for ContentAlign {
    fn from(v: AlignContent) -> Self {
        content(
            call!(
                &[4, v as u32],
                [crate::ref_style::ContentAlign::from(v) as u32]
            )[0],
        )
    }
}
