use alloc::{string::String, vec, vec::Vec};
use core::{cell::RefCell, fmt};
use exact_layout::GridLine;
use gd_native::host::Session;

type ResultLine<T> = Result<T, &'static str>;

pub struct GridLineNames(RefCell<Session>);

impl Default for GridLineNames {
    fn default() -> Self {
        let mut owner = Session::new(1).expect("grid name allocation");
        owner.create(0).expect("grid name slot");
        Self(RefCell::new(owner))
    }
}

impl Clone for GridLineNames {
    fn clone(&self) -> Self {
        let mut draft = Self::default();
        draft.import(self);
        draft
    }
}

struct LineMap<'a>(&'a [u8], &'a [u32]);

impl fmt::Debug for LineMap<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = f.debug_map();
        let mut at = 0;
        let mut rest = self.1;
        while let [length, count, words @ ..] = rest {
            let end = at + *length as usize;
            let (values, tail) = words.split_at(*count as usize);
            lines.entry(&core::str::from_utf8(&self.0[at..end]).unwrap(), &values);
            rest = tail;
            at = end;
        }
        lines.finish()
    }
}

impl fmt::Debug for GridLineNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (bytes, meta) = self.snapshot(true);
        f.debug_struct("GridLineNames")
            .field("lines", &LineMap(&bytes, &meta[1..]))
            .field("explicit_tracks", &meta[0])
            .finish()
    }
}

pub fn valid_name(name: &str) -> bool {
    GridLineNames::default()
        .0
        .get_mut()
        .valid(0, name.as_bytes())
        .unwrap()
}

fn decode(bits: u64) -> GridLine {
    match bits >> 32 {
        0 => GridLine::Auto,
        1 => GridLine::Line(bits as i32),
        2 => GridLine::Span(bits as u32),
        _ => unreachable!("grid line ABI"),
    }
}

impl GridLineNames {
    pub fn with_explicit_tracks(mut self, tracks: usize) -> Self {
        self.set_explicit_tracks(tracks);
        self
    }

    pub fn set_explicit_tracks(&mut self, tracks: usize) {
        assert!(self.0.get_mut().set_tracks(0, tracks as u64).unwrap());
    }

    pub fn split_template(s: &str) -> ResultLine<(String, Self)> {
        Self::split(s, None)
    }

    pub fn split_repeated_template(s: &str, copies: usize) -> ResultLine<(String, Self)> {
        Self::split(s, Some(copies))
    }

    fn split(s: &str, copies: Option<usize>) -> ResultLine<(String, Self)> {
        let mut result = Self::default();
        let owner = result.0.get_mut();
        let n = owner
            .split(
                0,
                s.as_bytes(),
                copies.is_some(),
                copies.unwrap_or(0) as u64,
            )
            .unwrap();
        if n == 0 {
            return Err("grid-line");
        }
        let mut dst = vec![0; n as usize];
        assert!(owner.read_sizes(0, &mut dst).unwrap());
        Ok((String::from_utf8(dst).unwrap(), result))
    }

    pub fn from_areas(rows: &[&str]) -> ResultLine<[Self; 2]> {
        let bytes = rows.concat();
        let lengths = rows
            .iter()
            .map(|s| u32::try_from(s.len()).map_err(|_| "grid-area"))
            .collect::<ResultLine<Vec<_>>>()?;
        let mut axes = [Self::default(), Self::default()];
        for (i, names) in axes.iter_mut().enumerate() {
            if !names
                .0
                .get_mut()
                .areas(0, bytes.as_bytes(), &lengths, i == 1)
                .unwrap()
            {
                return Err("grid-area");
            }
        }
        Ok(axes)
    }

    pub fn area_tracks(rows: &[&str]) -> [usize; 2] {
        let first = rows.first().copied().unwrap_or("");
        let pair = Self::default()
            .0
            .get_mut()
            .area_tracks(0, first.as_bytes(), rows.len().try_into().unwrap())
            .unwrap();
        [(pair >> 32) as usize, pair as u32 as usize]
    }

    fn snapshot(&self, debug: bool) -> (Vec<u8>, Vec<u32>) {
        let mut owner = self.0.borrow_mut();
        let sizes = owner.dimensions(0).unwrap();
        let mut bytes = vec![0; (sizes >> 32) as usize];
        let mut meta = vec![0; sizes as u32 as usize];
        assert!(owner.snapshot(0, debug, &mut bytes, &mut meta).unwrap());
        (bytes, meta)
    }

    fn import(&mut self, other: &Self) {
        let (bytes, meta) = other.snapshot(false);
        assert!(self.0.get_mut().merge(0, &bytes, &meta).unwrap());
    }

    pub fn merge(&mut self, other: &Self) {
        let mut draft = self.clone();
        draft.import(other);
        *self = draft;
    }

    fn query(
        &self,
        op: u32,
        a: &str,
        b: &str,
        x: i32,
        y: i32,
        n: u64,
        flag: bool,
    ) -> ResultLine<[GridLine; 2]> {
        let mut dst = [0_u64; 2];
        if !self
            .0
            .borrow_mut()
            .query(0, op, a.as_bytes(), b.as_bytes(), x, y, n, flag, &mut dst)
            .unwrap()
        {
            return Err("grid-line");
        }
        Ok(dst.map(decode))
    }

    pub fn resolve(&self, name: &str) -> ResultLine<GridLine> {
        Ok(self.query(0, name, "", 0, 0, 0, false)?[0])
    }

    pub fn resolve_edge(&self, name: &str, end: bool) -> ResultLine<GridLine> {
        Ok(self.query(1, name, "", 0, 0, 0, end)?[0])
    }

    pub fn resolve_nth(
        &self,
        name: &str,
        nth: i32,
        tracks: i32,
        unknown: bool,
    ) -> ResultLine<GridLine> {
        Ok(self.query(2, name, "", nth, 0, tracks as u32 as u64, unknown)?[0])
    }

    pub fn resolve_span_from(
        &self,
        anchor: i32,
        count: i32,
        name: &str,
        forward: bool,
        tracks: i32,
    ) -> ResultLine<GridLine> {
        Ok(self.query(3, name, "", anchor, count, tracks as u32 as u64, forward)?[0])
    }

    pub fn resolve_pair(
        &self,
        pair: [&str; 2],
        tracks: usize,
        unknown: bool,
    ) -> ResultLine<[GridLine; 2]> {
        self.query(4, pair[0], pair[1], 0, 0, tracks as u64, unknown)
    }
}
