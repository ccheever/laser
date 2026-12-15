use crate::{k, transform::encode};
pub const SCALED_ARC_LIMIT: f64 = 16777216.;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AuthoredCommand {
    pub verb: u8,
    pub args: [f64; 7],
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seg {
    Move(f32, f32),
    Line(f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Close,
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Path(pub Vec<Seg>);
fn decode(rows: &[u32], count: u32) -> Path {
    Path(
        rows[..count as usize * 7]
            .chunks_exact(7)
            .map(|row| {
                let [a, b, c, d, x, y] =
                    <[u32; 6]>::try_from(&row[1..]).unwrap().map(f32::from_bits);
                match row[0] {
                    1 => Seg::Move(x, y),
                    2 => Seg::Line(x, y),
                    3 => Seg::Cubic(a, b, c, d, x, y),
                    4 => Seg::Close,
                    _ => unreachable!(),
                }
            })
            .collect(),
    )
}
fn parse(s: &str) -> (Path, Vec<usize>, bool, Vec<AuthoredCommand>) {
    let mut rows = vec![0; s.len() * 7];
    let mut cmds = vec![0; s.len() * 9];
    let p = k::svg_parse_d(s.as_bytes(), &mut rows, &mut cmds).unwrap();
    assert!(!p.full);
    let mut ends = Vec::new();
    let mut args = Vec::new();
    for row in cmds[..p.commands as usize * 9].chunks_exact(9) {
        ends.push(row[8] as usize);
        args.push(AuthoredCommand {
            verb: row[0] as u8,
            args: <[u32; 7]>::try_from(&row[1..8])
                .unwrap()
                .map(|x| f32::from_bits(x) as f64),
        });
    }
    (decode(&rows, p.segments), ends, p.whole, args)
}
pub fn parse_d(s: &str) -> Path {
    parse(s).0
}
pub fn parse_d_commands(s: &str) -> (Path, Vec<usize>) {
    let (p, e, _, _) = parse(s);
    (p, e)
}
pub fn parse_d_whole(s: &str) -> Option<Path> {
    let (p, _, ok, _) = parse(s);
    ok.then_some(p)
}
pub fn parse_d_authored(s: &str) -> Option<Vec<AuthoredCommand>> {
    let (_, _, ok, a) = parse(s);
    ok.then_some(a)
}
pub fn parse_points(s: &str) -> Vec<(f32, f32)> {
    let mut dst = vec![0; s.len()];
    let n = k::svg_parse_points(s.as_bytes(), &mut dst).unwrap();
    dst[..n as usize * 2]
        .chunks_exact(2)
        .map(|p| (f32::from_bits(p[0]), f32::from_bits(p[1])))
        .collect()
}
impl Path {
    fn rows(&self) -> Vec<u32> {
        self.0
            .iter()
            .flat_map(|s| match *s {
                Seg::Move(x, y) => [1, 0, 0, 0, 0, x.to_bits(), y.to_bits()],
                Seg::Line(x, y) => [2, 0, 0, 0, 0, x.to_bits(), y.to_bits()],
                Seg::Cubic(a, b, c, d, x, y) => [
                    3,
                    a.to_bits(),
                    b.to_bits(),
                    c.to_bits(),
                    d.to_bits(),
                    x.to_bits(),
                    y.to_bits(),
                ],
                Seg::Close => [4, 0, 0, 0, 0, 0, 0],
            })
            .collect()
    }
    pub fn polyline(points: &[(f32, f32)], close: bool) -> Self {
        let xy: Vec<_> = points
            .iter()
            .flat_map(|p| [p.0.to_bits(), p.1.to_bits()])
            .collect();
        let mut dst = vec![0; 7 * (points.len() + 1)];
        let n = k::svg_polyline(&xy, points.len() as u32, close, &mut dst).unwrap();
        decode(&dst, n)
    }
    pub fn length(&self) -> f64 {
        k::svg_length(&self.rows(), self.0.len() as u32).unwrap()
    }
    pub fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let b = k::svg_bounds(&self.rows(), self.0.len() as u32).unwrap();
        b.ok.then_some((b.x, b.y, b.width, b.height))
    }
    pub fn transformed(&self, m: [f32; 6]) -> Self {
        let rows = self.rows();
        let mut dst = vec![0; rows.len()];
        let n = k::svg_transformed(&rows, self.0.len() as u32, &encode(m), &mut dst).unwrap();
        decode(&dst, n)
    }
}
