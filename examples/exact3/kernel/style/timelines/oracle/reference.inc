use exact_kernel_style::timeline::*;
use exact_kernel_style::TimelineAxis;
const AUTO: u64 = 2 << 32;
fn offset(v: Offset) -> u64 {
    match v {
        Offset::Px(x) => x.to_bits() as u64,
        Offset::Percent(x) => (1 << 32) | x.to_bits() as u64,
    }
}
fn inset(v: ViewTimelineInset) -> [u64; 2] {
    v.0.map(|x| x.map_or(AUTO, offset))
}
fn anon(x: Anonymous) -> [u64; 5] {
    match x {
        Anonymous::Scroll { axis, scroller } => [3, axis as u64, scroller as u64, AUTO, AUTO],
        Anonymous::View { axis, inset: i } => {
            let [a, b] = inset(i);
            [4, axis as u64, 0, a, b]
        }
    }
}
fn range(v: AnimationRange) -> [u64; 5] {
    let [a, b] = v.0.unwrap_or([RangeEdge::START, RangeEdge::END]);
    let name = |v: Option<RangeName>| v.map_or(0, |x| x as u64 + 1);
    [
        v.0.is_some() as u64,
        name(a.name),
        name(b.name),
        offset(a.offset),
        offset(b.offset),
    ]
}
fn parse(mode: u32, s: &str) -> Option<([u64; 5], String)> {
    let mut v = [0; 5];
    let text = match mode {
        0 => {
            let x = DragTimeline::parse(s)?;
            v[0] = x.name.is_some() as u64;
            v[1] = x.axis as u64;
            v[2] = x.name.as_ref().map_or(0, |a| a.len() as u64);
            x.css()
        }
        1 => {
            let x = AnimationTimeline::parse(s)?;
            if x.name().is_some() {
                v[0] = 1
            } else if x.clock().is_some() {
                v[0] = 2
            } else if let Some(a) = x.anonymous() {
                v = anon(a)
            }
            x.css()
        }
        2 => {
            let x = TimelineScope::parse(s)?;
            v[0] = match x {
                TimelineScope::None => 0,
                TimelineScope::All => 1,
                TimelineScope::Names(_) => 2,
            };
            x.css()
        }
        3 => {
            let x = TimelineName::parse(s)?;
            v[0] = x.0.is_some() as u64;
            x.css()
        }
        4 => {
            let x = AnimationRange::parse(s)?;
            v = range(x);
            x.css()
        }
        5 => {
            let x = ViewTimelineInset::parse(s)?;
            v[3..].copy_from_slice(&inset(x));
            x.css()
        }
        6 => {
            let x = AnimationTimeline(Some(s.into())).anonymous()?;
            v = anon(x);
            AnimationTimeline::parse(s)?.css()
        }
        _ => unreachable!(),
    };
    Some((v, text))
}
