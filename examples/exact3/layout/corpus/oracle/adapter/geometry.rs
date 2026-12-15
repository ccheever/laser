use crate::lc as k;
use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub rect: [i32; 4],
    pub scroll: [i32; 2],
    pub port: Option<[i32; 4]>,
    pub text: Option<Vec<[i32; 4]>>,
    pub pieces: Option<Vec<[i32; 4]>>,
    pub fragments: Option<Vec<[i32; 4]>>,
}
impl Frame {
    pub fn new(rect: [i32; 4], scroll: [i32; 2], port: Option<[i32; 4]>) -> Self {
        let mut row = [0; 17];
        assert!(k::lc_geometry_new(
            &rect,
            &scroll,
            port.as_ref().map_or(&[][..], |a| &a[..]),
            &mut row
        )
        .unwrap());
        Self {
            rect: row[1..5].try_into().unwrap(),
            scroll: row[5..7].try_into().unwrap(),
            port: (row[0] & 2 != 0).then(|| row[7..11].try_into().unwrap()),
            text: None,
            pieces: None,
            fragments: None,
        }
    }
    pub fn inline(&self) -> bool {
        k::lc_geometry_inline(flags(self)).unwrap()
    }
}
fn flags(f: &Frame) -> u32 {
    1 | (u32::from(f.port.is_some()) << 1)
        | (u32::from(f.text.is_some()) << 2)
        | (u32::from(f.pieces.is_some()) << 3)
        | (u32::from(f.fragments.is_some()) << 4)
}
pub type Frames = Vec<Option<Frame>>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Difference {
    pub node: usize,
    pub edge: &'static str,
    pub expected: Option<i32>,
    pub actual: Option<i32>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    pub difference: Option<Difference>,
    pub unpublished: usize,
}
const EDGES: &[&str] = &[
    "",
    "box",
    "pieces",
    "fragments",
    "lines",
    "scrollport",
    "x",
    "y",
    "width",
    "height",
    "piece-x",
    "piece-y",
    "piece-width",
    "piece-height",
    "line-x",
    "line-y",
    "line-width",
    "line-height",
    "port-x",
    "port-y",
    "port-width",
    "port-height",
    "scroll-width",
    "scroll-height",
];
impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let edge = EDGES.iter().position(|&e| e == self.edge).unwrap();
        let mask = i32::from(self.expected.is_some()) | (i32::from(self.actual.is_some()) << 1);
        let row = [
            u32::try_from(self.node).unwrap() as i32,
            edge as i32,
            mask,
            self.expected.unwrap_or(0),
            self.actual.unwrap_or(0),
        ];
        let mut buf = [0; 64];
        let n = usize::try_from(k::lc_geometry_format(&row, &mut buf).unwrap()).unwrap();
        f.write_str(std::str::from_utf8(&buf[..n]).unwrap())
    }
}
fn tape(rows: &Frames) -> Vec<i32> {
    let mut words = vec![0; 1 + 17 * rows.len()];
    words[0] = i32::try_from(rows.len()).unwrap();
    for (i, frame) in rows.iter().enumerate() {
        let Some(f) = frame else { continue };
        let p = 1 + 17 * i;
        words[p] = flags(f) as i32;
        words[p + 1..p + 5].copy_from_slice(&f.rect);
        words[p + 5..p + 7].copy_from_slice(&f.scroll);
        if let Some(port) = f.port {
            words[p + 7..p + 11].copy_from_slice(&port);
        }
        for (j, list) in [&f.text, &f.pieces, &f.fragments].into_iter().enumerate() {
            if let Some(rects) = list {
                words[p + 11 + 2 * j] = u32::try_from(words.len()).unwrap() as i32;
                words[p + 12 + 2 * j] = i32::try_from(rects.len()).unwrap();
                for rect in rects {
                    words.extend(rect);
                }
            }
        }
    }
    words
}
fn difference(row: &[i32]) -> Option<Difference> {
    (row[1] != 0).then(|| Difference {
        node: row[0] as usize,
        edge: EDGES[row[1] as usize],
        expected: (row[2] & 1 != 0).then_some(row[3]),
        actual: (row[2] & 2 != 0).then_some(row[4]),
    })
}
pub fn compare(want: &Frames, got: &Frames) -> Option<Difference> {
    let mut row = [0; 5];
    assert_eq!(
        k::lc_geometry_compare(&tape(want), &tape(got), &mut row).unwrap(),
        0,
        "different authored box counts"
    );
    difference(&row)
}
pub fn compare_all(want: &Frames, got: &Frames) -> Comparison {
    compare_with(want, got, || {})
}
fn compare_with(want: &Frames, got: &Frames, mut observe: impl FnMut()) -> Comparison {
    let mut row = [0; 8];
    assert_eq!(
        k::lc_geometry_compare_all(&tape(want), &tape(got), &mut row).unwrap(),
        0,
        "different authored box counts"
    );
    let work = u64::from(row[6] as u32) | (u64::from(row[7] as u32) << 32);
    for _ in 0..work {
        observe();
    }
    Comparison {
        difference: difference(&row),
        unpublished: row[5] as usize,
    }
}
pub fn unpublished_in(want: &Frames, got: &Frames) -> Vec<usize> {
    let mut ids = vec![0; want.len()];
    let n =
        usize::try_from(k::lc_geometry_unpublished_in(&tape(want), &tape(got), &mut ids).unwrap())
            .unwrap();
    ids[..n].iter().map(|&v| v as usize).collect()
}
