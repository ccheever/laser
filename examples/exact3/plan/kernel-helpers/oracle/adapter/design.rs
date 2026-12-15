use crate::{
    Read, k,
    pack::{self, Wire},
};
use exact_plan::Plan;

impl Read<'_> {
    fn optional(&mut self) -> Option<String> {
        if self.0.starts_with(&[255; 4]) {
            self.word();
            None
        } else {
            Some(self.string())
        }
    }
    fn tokens(&mut self) -> Vec<Token> {
        (0..self.word())
            .map(|_| Token {
                name: self.string(),
                value: self.string(),
                slices: (0..self.word()).map(|_| self.string()).collect(),
            })
            .collect()
    }
    fn edit(&mut self) -> Edit {
        Edit {
            structure: self.string(),
            base: self.optional(),
            design: self.string(),
            tokens: self.tokens(),
            scrub: self.optional().map(|id| Scrub {
                id,
                rev: self.word() as u64 | (self.word() as u64) << 32,
                run: self.optional(),
            }),
        }
    }
}
impl Scrub {
    pub fn older(&self, last: &Scrub, retired: &[String]) -> bool {
        let mut w = Wire::default();
        w.age(self, last, retired);
        k::kh_older(&w.0).unwrap()
    }
}
pub fn structure(p: &Plan) -> String {
    let mut dst = vec![0; 64];
    let data = p.encode();
    let mut tmp = vec![0; data.len()];
    let mut q = vec![0; data.len() * 2];
    let mut n = k::kh_structure(&data, &mut q, &mut tmp, &mut dst).unwrap();
    while n == u32::MAX {
        tmp.resize(tmp.len() * 2, 0);
        n = k::kh_structure(&data, &mut q, &mut tmp, &mut dst).unwrap();
    }
    crate::text(dst, n)
}
pub fn shape(p: &Plan) -> String {
    let data = pack::plan(p, &[]);
    let mut dst = vec![0; 64];
    let mut tmp = vec![0; data.len()];
    loop {
        let n = k::kh_shape(&data, &mut tmp, &mut dst).unwrap();
        if n != u32::MAX {
            return crate::text(dst, n);
        }
        tmp.resize(tmp.len() * 2, 0);
    }
}
pub fn tokens(p: &Plan) -> Vec<Token> {
    let data = pack::plan(p, &[]);
    let mut buf = vec![0; data.len()];
    loop {
        let n = k::kh_tokens(&data, &mut buf).unwrap();
        if n != u32::MAX {
            return Read(&buf[..n as usize]).tokens();
        }
        buf.resize(buf.len() * 2, 0);
    }
}
pub fn digest(t: &[Token]) -> String {
    let mut w = Wire::default();
    w.tokens(t);
    let mut dst = vec![0; 64];
    let n = k::kh_digest(&w.0, &mut vec![0; w.0.len()], &mut dst).unwrap();
    crate::text(dst, n)
}
fn make(mode: u32, shape: &str, old: &[Token], to: &[Token], notice: Option<&str>) -> Option<Edit> {
    let mut a = Wire::default();
    let mut b = Wire::default();
    a.tokens(old);
    b.tokens(to);
    let data = notice.map_or(b.0.as_slice(), str::as_bytes);
    let mut buf = vec![0; shape.len() + data.len() * 2 + 180];
    let n = k::kh_batch(
        mode,
        shape.as_bytes(),
        &a.0,
        data,
        &mut vec![0; a.0.len() + data.len()],
        &mut buf,
    )
    .unwrap();
    (n != 0).then(|| Read(&buf[..n as usize]).edit())
}
pub fn batch(shape: &str, old: &[Token], to: &[Token]) -> Option<Edit> {
    make(0, shape, old, to, None)
}
pub fn snapshot(shape: &str, t: &[Token]) -> Edit {
    make(1, shape, &[], t, None).unwrap()
}
pub fn notice(shape: &str, d: &str) -> Edit {
    make(2, shape, &[], &[], Some(d)).unwrap()
}
impl Edit {
    pub fn json(&self) -> String {
        let mut w = Wire::default();
        w.edit(self);
        let mut buf = vec![0; w.0.len() * 8 + 160];
        let n = k::kh_edit_json(&w.0, &mut buf).unwrap();
        crate::text(buf, n)
    }
    pub fn parse(text: &str) -> Option<Edit> {
        let (mut j, mut d) = crate::scratch(text.as_bytes());
        let mut buf = vec![0; text.len() * 4 + 24];
        let n = k::kh_edit_parse(text.as_bytes(), &mut j, &mut d, &mut buf).unwrap();
        (n != 0).then(|| Read(&buf[..n as usize]).edit())
    }
}
