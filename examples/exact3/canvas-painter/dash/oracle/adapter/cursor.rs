use dash_k::host::Session;
use exact_canvas_painter::dashes::{Centreline, Refusal, Stroke};
use exact_gpu_painter::{Allowance, Contour, Path, PathVerb, Point, Transform};

#[cfg(test)]
pub const CUT_LIMIT: usize = dash_k::LIMIT;
pub struct Meter {
    pub left: Allowance,
    pub work: u64,
    pub visits: u64,
    events: usize,
}
impl Meter {
    pub fn new(left: Allowance) -> Self {
        Self {
            left,
            work: 0,
            visits: 0,
            events: 0,
        }
    }
    #[cfg(test)]
    pub fn unlimited() -> Self {
        Self::new(Allowance::unlimited())
    }
    #[cfg(test)]
    pub fn transitions(&self) -> usize {
        CUT_LIMIT - self.events
    }
    fn update(&mut self, t: &[u64]) {
        self.left.0 = usize::try_from(t[0]).unwrap();
        self.work += t[1];
        self.visits += t[2];
        self.events += usize::try_from(t[3]).unwrap();
    }
}

fn fits(n: usize, verbs: bool) -> bool {
    u64::try_from(n).is_ok_and(|n| dash_k::dash_fits(n, verbs).unwrap())
}

// Keep individual loans small. This is a batch size, never a limit on
// the number of items. In particular, do not trust or act on size_hint.
const BATCH: usize = 4096;

pub fn accept(input: impl Iterator<Item = f64>) -> Option<(Session, u32)> {
    let mut unit = Session::new(1).unwrap();
    unit.create(0).unwrap();
    let mut bits = Vec::new();
    let mut available = true;
    for x in input {
        if available {
            if bits.len() == BATCH {
                available = unit.feed(0, &bits).unwrap();
                bits.clear();
            }
            bits.push(x.to_bits());
        }
    }
    if !available {
        return None;
    }
    let code = unit.accept(0, &bits).unwrap();
    if std::env::var_os("DASH_TRACE").is_some() {
        eprintln!("DashUnit.accept returned {code}");
    }
    Some((unit, code))
}

fn encode(verbs: &[PathVerb], t: Transform) -> Option<Vec<u64>> {
    if !fits(verbs.len(), true) {
        return None;
    }
    let mut src = vec![0; 14];
    src[0] = 1;
    src[7..13].copy_from_slice(&t.0.map(|x| f64::from(x).to_bits()));
    src[13] = u64::try_from(verbs.len()).unwrap();
    for verb in verbs {
        let z = [0.; 2];
        let (tag, a, b, c) = match *verb {
            PathVerb::Move(a) => (0, a, z, z),
            PathVerb::Line(a) => (1, a, z, z),
            PathVerb::Quad(a, b) => (2, a, b, z),
            PathVerb::Cubic(a, b, c) => (3, a, b, c),
            PathVerb::QuarterArc(a, b, c) => (4, a, b, c),
            PathVerb::Close => (5, z, z, z),
        };
        src.push(tag);
        for p in [a, b, c] {
            src.push(u64::from(p[0].to_bits()) | (u64::from(p[1].to_bits()) << 32));
        }
    }
    Some(src)
}
#[cfg(test)]
fn point(a: &[u32]) -> Point {
    [f32::from_bits(a[0]), f32::from_bits(a[1])]
}
#[cfg(test)]
fn points(a: &[u32]) -> Vec<Point> {
    a.chunks_exact(2).map(point).collect()
}
fn finish(
    u: &mut Session,
    status: u32,
    trace: &[u64],
    m: &mut Meter,
) -> Result<Centreline, Refusal> {
    m.update(trace);
    match status {
        1 => return Err(Refusal::Transitions),
        2 => return Err(Refusal::Exhausted),
        0 | 5 => {}
        _ => panic!("invalid K request"),
    }
    let n = usize::try_from(u.size(0).unwrap()).map_err(|_| Refusal::Exhausted)?;
    let mut words = vec![0; n];
    if status == 5 || n > BATCH {
        let mut offset = 0u64;
        for chunk in words.chunks_mut(BATCH) {
            assert!(u.read_part(0, offset, chunk).unwrap());
            offset += u64::try_from(chunk.len()).unwrap();
        }
    } else {
        assert!(u.read(0, &mut words).unwrap());
    }
    let mut cut = Centreline::default();
    assert_eq!(&words[..2], &[0, trace[0]]);
    let mut rest = &words[2..];
    while !rest.is_empty() {
        let n = usize::try_from(rest[0]).unwrap();
        let flag = rest[1];
        let (p, r) = rest[2..].split_at(n);
        rest = r;
        let pts = p
            .iter()
            .map(|&v| [v as u32, (v >> 32) as u32].map(f32::from_bits));
        match flag {
            0 => cut.runs.push(Contour {
                points: pts.collect(),
                closed: false,
            }),
            2 => cut.dots.extend(pts),
            _ => panic!("invalid K contour"),
        }
    }
    Ok(cut)
}
pub fn stroke(u: &mut Session, s: &Stroke, m: &mut Meter) -> Result<Centreline, Refusal> {
    let verbs = s.path.verbs();
    let count = u32::try_from(verbs.len()).map_err(|_| Refusal::Exhausted)?;
    let mut q = if verbs.len() > BATCH {
        for part in verbs.chunks(BATCH) {
            let loan = encode(part, s.matrix).ok_or(Refusal::Exhausted)?;
            if !u.stage(0, &loan).unwrap() {
                return Err(Refusal::Exhausted);
            }
        }
        let mut header = encode(&[], s.matrix).ok_or(Refusal::Exhausted)?;
        header[13] = u64::from(count);
        header
    } else {
        encode(verbs, s.matrix).ok_or(Refusal::Exhausted)?
    };
    q[1] = m.left.0 as u64;
    q[2..4].copy_from_slice(&s.shift.map(f64::to_bits));
    q[4] = s.rectangle as u64;
    q[5] = s.caps as u64;
    q[6] = s.offset.to_bits();
    let mut trace = [0; 4];
    let status = u.cut(0, &q, &mut trace).unwrap();
    if std::env::var_os("DASH_TRACE").is_some() {
        eprintln!("DashUnit.cut returned {status}");
    }
    finish(u, status, &trace, m)
}

#[cfg(test)]
pub use private::*;
#[cfg(test)]
mod private {
    use super::*;
    use crate::measure::{Chord, Measured, Piece};
    use exact_gpu_painter::Exhausted;

    #[derive(Debug)]
    pub struct Held<T>(Vec<T>);
    impl<T> Default for Held<T> {
        fn default() -> Self {
            Self(vec![])
        }
    }
    impl<T> Held<T> {
        pub fn paid<S>(items: impl Iterator<Item = S>, each: impl FnMut(S) -> T) -> Self {
            Self(items.map(each).collect())
        }
        pub fn len(&self) -> usize {
            self.0.len()
        }
        pub fn all(&self) -> &[T] {
            &self.0
        }
    }
    pub struct Cursor<'a>(&'a Path);
    impl<'a> Cursor<'a> {
        pub fn over(p: &'a Path) -> Self {
            Self(p)
        }
    }
    pub fn fixture(
        u: &mut Session,
        cs: &Held<Measured>,
        rectangle: bool,
        offset: f64,
        t: Transform,
        caps: bool,
        shift: [f64; 2],
        m: &mut Meter,
    ) -> Result<Centreline, Refusal> {
        let mut src = t.0.map(f32::to_bits).to_vec();
        for c in cs.all() {
            let i = src.len();
            src.extend_from_slice(&c.raw);
            src[i + 1] = c.closed as u32;
        }
        let params = [shift[0], shift[1], offset].map(f64::to_bits);
        let mut trace = [m.left.0 as u64, 0, 0, 0];
        let status = u
            .fixture(
                0,
                &src,
                caps as u32 + 2 * rectangle as u32,
                &params,
                &mut trace,
            )
            .unwrap();
        if std::env::var_os("DASH_TRACE").is_some() {
            eprintln!("DashUnit.fixture returned {status}");
        }
        finish(u, status, &trace, m)
    }

    fn inspect(
        op: u32,
        src: &[u32],
        args: &[u32],
        m: &mut Meter,
        pos: &mut [u64; 2],
        shift: [f64; 2],
    ) -> Result<Vec<u32>, Exhausted> {
        probe(op, src, args, m, pos, shift, &[])
    }
    fn probe(
        op: u32,
        src: &[u32],
        args: &[u32],
        m: &mut Meter,
        pos: &mut [u64; 2],
        shift: [f64; 2],
        q: &[u64],
    ) -> Result<Vec<u32>, Exhausted> {
        let mut dst = vec![0; 64];
        loop {
            let mut trace = [
                m.left.0 as u64,
                0,
                0,
                0,
                pos[0],
                pos[1],
                shift[0].to_bits(),
                shift[1].to_bits(),
            ];
            let n = dash_k::dash_inspect(op, src, args, q, &mut trace, &mut dst).unwrap();
            if std::env::var_os("DASH_TRACE").is_some() {
                eprintln!("dash_inspect {op} returned {n}");
            }
            if n == u32::MAX - 1 {
                panic!("a chord's piece");
            }
            if n == u32::MAX {
                m.update(&trace);
                pos.copy_from_slice(&trace[4..6]);
                return Err(Exhausted);
            }
            if n as usize <= dst.len() {
                m.update(&trace);
                pos.copy_from_slice(&trace[4..6]);
                dst.truncate(n as usize);
                return Ok(dst);
            }
            dst.resize(n as usize, 0);
        }
    }
    fn encode_piece(p: Piece) -> Vec<u32> {
        let (kind, a, b, c, d) = match p {
            Piece::Line([a, b]) => (1, a, b, b, b),
            Piece::Quad([a, b, c]) => (2, a, b, c, c),
            Piece::Cubic([a, b, c, d]) => (3, a, b, c, d),
        };
        let mut raw = vec![kind];
        raw.extend([a, b, c, d].into_iter().flatten().map(f32::to_bits));
        raw
    }
    fn piece(p: &[u32]) -> Piece {
        let (a, b, c, d) = (
            point(&p[1..]),
            point(&p[3..]),
            point(&p[5..]),
            point(&p[7..]),
        );
        match p[0] {
            1 => Piece::Line([a, b]),
            2 => Piece::Quad([a, b, c]),
            3 => Piece::Cubic([a, b, c, d]),
            _ => unreachable!(),
        }
    }
    fn decode(mut data: &[u32]) -> Held<Measured> {
        let mut all = vec![];
        while !data.is_empty() {
            let i = 4 + 9 * data[2] as usize;
            let (raw, tail) = data.split_at(i + 3 * data[3] as usize);
            let pieces = Held(raw[4..i].chunks_exact(9).map(piece).collect());
            let chords = Held(
                raw[i..]
                    .chunks_exact(3)
                    .map(|p| Chord {
                        distance: f32::from_bits(p[0]),
                        piece: p[1],
                    })
                    .collect(),
            );
            all.push(Measured {
                pieces,
                chords,
                closed: raw[1] != 0,
                raw: raw.to_vec(),
            });
            data = tail;
        }
        Held(all)
    }
    pub fn measured(c: Cursor, t: Transform, m: &mut Meter) -> Result<Held<Measured>, Exhausted> {
        Ok(decode(&probe(
            0,
            &[],
            &[],
            m,
            &mut [0; 2],
            [0.; 2],
            &encode(c.0.verbs(), t).ok_or(Exhausted)?,
        )?))
    }
    pub fn append(
        c: &mut Measured,
        measured: [Point; 4],
        p: Piece,
        tol: f32,
        m: &mut Meter,
    ) -> Result<bool, Exhausted> {
        let mut args = encode_piece(p);
        args.push(tol.to_bits());
        args.extend(measured.into_iter().flatten().map(f32::to_bits));
        let mut grew = [0; 2];
        if c.raw.is_empty() {
            c.raw = vec![0; 4];
        }
        *c = decode(&inspect(1, &c.raw, &args, m, &mut grew, [0.; 2])?)
            .0
            .pop()
            .unwrap();
        Ok(grew[0] != 0)
    }
    pub fn eval(p: Piece, between: bool, a: f64, b: f64) -> [[f64; 2]; 4] {
        let mut dst = [0; 8];
        assert!(dash_k::dash_eval_piece(&encode_piece(p), between, a, b, &mut dst).unwrap());
        if std::env::var_os("DASH_TRACE").is_some() {
            eprintln!("dash_eval_piece {between} returned");
        }
        std::array::from_fn(|i| [f64::from_bits(dst[2 * i]), f64::from_bits(dst[2 * i + 1])])
    }
    pub struct Walk<'a> {
        pub c: &'a Measured,
        pub pos: [u64; 2],
        pub shift: [f64; 2],
    }
    impl Walk<'_> {
        pub fn locate(&mut self, d: f32, m: &mut Meter) -> Result<Option<(Chord, f32)>, Exhausted> {
            let r = inspect(2, &self.c.raw, &[d.to_bits()], m, &mut self.pos, self.shift)?;
            if r.is_empty() {
                return Ok(None);
            }
            Ok(Some((
                self.c.chords.all()[usize::try_from(self.pos[0]).unwrap() - 1],
                f32::from_bits(r[1]),
            )))
        }
        pub fn piece(&mut self, i: u32, m: &mut Meter) -> Result<Piece, Exhausted> {
            Ok(piece(&inspect(
                3,
                &self.c.raw,
                &[i],
                m,
                &mut self.pos,
                self.shift,
            )?))
        }
        pub fn segment(
            &mut self,
            a: f32,
            b: f32,
            t: Transform,
            m: &mut Meter,
        ) -> Result<Vec<Point>, Exhausted> {
            let mut args = t.0.map(f32::to_bits).to_vec();
            args.extend([a.to_bits(), b.to_bits()]);
            Ok(points(&inspect(
                4,
                &self.c.raw,
                &args,
                m,
                &mut self.pos,
                self.shift,
            )?))
        }
    }
    pub fn tidy(p: &mut Vec<Point>, t: Transform) {
        let src: Vec<_> = p.iter().flatten().map(|x| x.to_bits()).collect();
        *p = points(
            &inspect(
                5,
                &src,
                &t.0.map(f32::to_bits),
                &mut Meter::unlimited(),
                &mut [0; 2],
                [0.; 2],
            )
            .unwrap(),
        );
    }
}
