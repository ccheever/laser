use laser_style as k;
use std::sync::atomic::{AtomicU32, Ordering};
static LINKED: AtomicU32 = AtomicU32::new(0);
pub fn link() {
    LINKED.store(k::ks_timeline_link().unwrap(), Ordering::Release);
}
pub fn is_linked() -> bool {
    k::ks_timeline_is_linked(LINKED.load(Ordering::Acquire)).unwrap()
}
type Words = [u64; 5];
fn convert(mut f: impl FnMut(&mut [u8]) -> i64) -> Option<String> {
    let mut bytes = vec![0; 64];
    let mut n = f(&mut bytes);
    if n == -1 {
        return None;
    }
    if n < -1 {
        let needed = u32::try_from(-2 - n).ok()?;
        bytes.resize(usize::try_from(needed).ok()?, 0);
        n = f(&mut bytes);
        assert_eq!(n, i64::from(needed));
    }
    let end = usize::try_from(n).ok()?;
    assert!(end <= bytes.len());
    bytes.truncate(end);
    Some(String::from_utf8(bytes).unwrap())
}
fn read(mode: u32, s: &str) -> Option<(Words, String)> {
    u32::try_from(s.len()).ok()?;
    let mut v = [0; 5];
    let text =
        convert(|dst| k::ks_timeline_parse(mode, s.as_bytes(), is_linked(), &mut v, dst).unwrap())?;
    Some((v, text))
}
fn write_css(mode: u32, v: Words, s: &str) -> String {
    convert(|dst| k::ks_timeline_css(mode, &v, s.as_bytes(), dst).unwrap()).unwrap()
}
fn offset(v: u64) -> Offset {
    let x = f32::from_bits(v as u32);
    match v >> 32 {
        0 => Offset::Px(x),
        1 => Offset::Percent(x),
        _ => unreachable!(),
    }
}
fn packed(v: Offset) -> u64 {
    match v {
        Offset::Px(n) => n.to_bits() as u64,
        Offset::Percent(n) => (1 << 32) | n.to_bits() as u64,
    }
}
fn name(n: u64) -> Option<RangeName> {
    n.checked_sub(1).map(|index| range::NAMES[index as usize])
}
impl DragTimeline {
    pub fn parse(css: &str) -> Option<Self> {
        let (v, mut text) = read(0, css)?;
        text.truncate(usize::try_from(v[2]).ok()?);
        Some(Self {
            name: (v[0] != 0).then_some(text),
            axis: [Axis::X, Axis::Y][v[1] as usize],
        })
    }
    pub fn css(&self) -> String {
        write_css(
            0,
            [self.name.is_some() as u64, self.axis as u64, 0, 0, 0],
            self.name.as_deref().unwrap_or(""),
        )
    }
}
impl AnimationTimeline {
    pub fn parse(css: &str) -> Option<Self> {
        let (v, t) = read(1, css)?;
        Some(Self((v[0] != 0).then_some(t)))
    }
    pub fn name(&self) -> Option<&str> {
        let s = self.0.as_deref().unwrap_or("");
        u32::try_from(s.len()).ok()?;
        k::ks_animation_timeline_name(s.as_bytes())
            .unwrap()
            .then_some(s)
    }
    pub fn clock(&self) -> Option<&str> {
        let s = self.0.as_deref().unwrap_or("");
        u32::try_from(s.len()).ok()?;
        let b = k::ks_animation_timeline_clock(s.as_bytes()).unwrap();
        (b.count != 0).then(|| &s[b.first as usize..][..b.count as usize])
    }
    pub fn anonymous(&self) -> Option<Anonymous> {
        let (v, _) = read(6, self.0.as_deref().unwrap_or(""))?;
        let axis = crate::TimelineAxis::ALL[v[1] as usize];
        Some(match v[0] {
            3 => Anonymous::Scroll {
                axis,
                scroller: [Scroller::Nearest, Scroller::Root, Scroller::Itself][v[2] as usize],
            },
            4 => Anonymous::View {
                axis,
                inset: scroll::unpack(v),
            },
            _ => unreachable!(),
        })
    }
    pub fn css(&self) -> String {
        write_css(
            1,
            [self.0.is_some() as u64, 0, 0, 0, 0],
            self.0.as_deref().unwrap_or(""),
        )
    }
}
impl TimelineScope {
    pub fn parse(css: &str) -> Option<Self> {
        let (v, t) = read(2, css)?;
        Some(match v[0] {
            0 => Self::None,
            1 => Self::All,
            2 => Self::Names(t),
            _ => unreachable!(),
        })
    }
    fn parts(&self) -> (u32, &str) {
        match self {
            Self::None => (0, ""),
            Self::All => (1, ""),
            Self::Names(n) => (2, n),
        }
    }
    pub fn css(&self) -> String {
        let (tag, s) = self.parts();
        write_css(2, [tag as u64, 0, 0, 0, 0], s)
    }
    pub fn scopes(&self, name: &str) -> bool {
        let (tag, s) = self.parts();
        k::ks_timeline_scope_scopes(tag, s.as_bytes(), name.as_bytes()).unwrap()
    }
}
