use super::{k, offset, packed, read, write_css, Words};
pub(super) fn unpack(v: Words) -> ViewTimelineInset {
    ViewTimelineInset([v[3], v[4]].map(|n| (n != 2 << 32).then(|| offset(n))))
}
impl TimelineName {
    pub fn parse(css: &str) -> Option<Self> {
        let (v, t) = read(3, css)?;
        Some(Self((v[0] != 0).then_some(t)))
    }
    pub fn css(&self) -> String {
        write_css(
            3,
            [self.0.is_some() as u64, 0, 0, 0, 0],
            self.0.as_deref().unwrap_or(""),
        )
    }
}
impl ViewTimelineInset {
    pub fn parse(css: &str) -> Option<Self> {
        Some(unpack(read(5, css)?.0))
    }
    fn words(&self) -> Words {
        let [a, b] = self.0.map(|x| x.map_or(2 << 32, packed));
        [0, 0, 0, a, b]
    }
    pub fn css(&self) -> String {
        write_css(5, self.words(), "")
    }
    pub fn is_finite(&self) -> bool {
        k::ks_timeline_finite(&self.words()).unwrap()
    }
}
pub fn reads_x(axis: TimelineAxis) -> bool {
    k::ks_timeline_reads_x(axis as u32).unwrap()
}
