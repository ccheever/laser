use crate::{At, Folded, Half, Length, Value};
use laser_forma as k;

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn word(&mut self) -> u32 {
        let (w, rest) = self.0.split_at(4);
        self.0 = rest;
        u32::from_le_bytes(w.try_into().unwrap())
    }
    fn text(&mut self) -> String {
        let n = self.word() as usize;
        let (v, rest) = self.0.split_at(n);
        self.0 = rest;
        std::str::from_utf8(v).unwrap().to_string()
    }
}
fn diagnostics(mut s: &[u8]) -> Vec<Diagnostic> {
    let mut errors = vec![];
    while !s.is_empty() {
        let mut r = Reader(s);
        let size = r.word() as usize;
        let id = match r.word() {
            100 => "forma-header",
            101 => "forma-indent",
            102 => "forma-block",
            103 => "forma-syntax",
            104 => "forma-component",
            105 => "forma-fmt",
            106 => "forma-edit",
            107 => "forma-value-size",
            108 => "forma-value-depth",
            _ => unreachable!(),
        };
        let line = r.word();
        let col = r.word();
        errors.push(Diagnostic {
            id,
            line,
            col,
            message: std::str::from_utf8(&s[16..size]).unwrap().into(),
        });
        s = &s[size..]
    }
    errors
}
// Every slice reaches K with a 32-bit length. K decides whether each
// size fits and its refusal replaces a narrowed length or a trap.
pub(crate) fn fits(sizes: &[usize]) -> Result<(), Vec<Diagnostic>> {
    let mut err = vec![0; 128];
    for &size in sizes {
        let wide = u64::try_from(size).unwrap_or(u64::MAX);
        let n = k::forma_edit_size(wide, &mut err).unwrap();
        if n != 0 {
            return Err(diagnostics(&err[..n as usize]));
        }
    }
    Ok(())
}
// Rust answers these calls for any size. K refuses past 2^32 bytes.
fn must_fit(sizes: &[usize]) {
    if let Err(e) = fits(sizes) {
        panic!("{}", e[0].message)
    }
}
// A K count already passed the size check.
fn word(n: usize) -> u32 {
    must_fit(&[n]);
    u32::try_from(n).unwrap()
}
// Packed K answers carry a status above bit 32 and a length below it.
fn low(x: u64) -> usize {
    (x & 0xffff_ffff) as usize
}
fn restore(s: &[u8]) -> Op {
    let mut r = Reader(s);
    let line = r.word();
    let remove = r.word();
    let newline = r.word() != 0;
    let lines = (0..r.word()).map(|_| r.text()).collect();
    assert!(r.0.is_empty());
    Op::Restore {
        line,
        remove,
        lines,
        newline,
    }
}

pub(crate) fn role_key(roles: &[(String, bool)], name: &str) -> Option<String> {
    let data = role_bytes(roles.iter().map(|(s, b)| (s.as_str(), *b)));
    must_fit(&[data.len(), name.len()]);
    roles
        .get(k::forma_edit_role(&data, name.as_bytes()).unwrap() as usize)
        .map(|r| r.0.clone())
}
pub(crate) fn token_index(
    design: &Design,
    roles: &[(String, bool)],
    name: &str,
) -> Result<usize, Vec<Diagnostic>> {
    let data = role_bytes(roles.iter().map(|(s, b)| (s.as_str(), *b)));
    let mut names = vec![];
    for t in &design.tokens {
        string(&mut names, &t.name.value);
    }
    fits(&[data.len(), names.len(), name.len() + 128])?;
    let mut err = vec![0; name.len() + 128];
    let x = k::forma_edit_lookup(&names, &data, name.as_bytes(), &mut err).unwrap();
    if x >> 32 == 0 {
        Ok(x as usize)
    } else {
        Err(diagnostics(&err[..low(x)]))
    }
}
pub(crate) fn meta_word(key: &str, value: &str) -> String {
    must_fit(&[key.len() + 2 * value.len() + 4]);
    let mut buf = vec![0; key.len() + 2 * value.len() + 4];
    let n = k::forma_edit_meta(key.as_bytes(), value.as_bytes(), &mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
pub(crate) fn valid(op: &Op) -> Result<(), Vec<Diagnostic>> {
    let p = packet(std::slice::from_ref(op));
    let n = p.len() + 256;
    fits(&[n])?;
    let mut err = vec![0; n];
    let e = k::forma_edit_valid(&p, 0, &mut vec![0; n], &mut vec![0; n], &mut err).unwrap();
    if e == 0 {
        Ok(())
    } else {
        Err(diagnostics(&err[..e as usize]))
    }
}

/// One declaration retained by the lookup session.
#[derive(Clone)]
pub struct Declaration {
    /// Authored spelling and location.
    pub name: At<String>,
    kind: u32,
    ranged: u32,
}
impl Declaration {
    /// Whether the selected row is a dial.
    pub fn is_dial(&self) -> bool {
        k::forma_edit_is_dial(self.kind).unwrap()
    }
    /// Convert the selected declaration to an operation.
    pub fn set(&self, value: &str) -> Result<Op, Vec<Diagnostic>> {
        let name = self.name.value.clone();
        fits(&[name.len() + 256, value.len()])?;
        let mut err = vec![0; name.len() + 256];
        match k::forma_edit_declare(
            name.as_bytes(),
            value.as_bytes(),
            self.kind,
            self.ranged,
            &mut err,
        )
        .unwrap()
        {
            0 => Ok(Op::SetDial {
                name,
                value: value.into(),
            }),
            1 => Ok(Op::SetToken {
                name,
                when: vec![],
                value: value.into(),
                at: None,
                comment: None,
            }),
            n => Err(diagnostics(&err[..n as usize])),
        }
    }
}
/// A session owns the K declaration index and the returned Rust references.
pub struct EditNames {
    t: Vec<u8>,
    roles: Vec<u8>,
    heads: Vec<u32>,
    rows: Vec<u32>,
    names: Vec<Declaration>,
}
impl EditNames {
    /// Parse and index the design.
    pub fn parse(text: &str, vocab: &Vocab) -> Result<Self, Vec<Diagnostic>> {
        let s = text.as_bytes();
        fits(&[s.len()])?;
        let count = k::forma_lines(s, &mut []).unwrap() as usize;
        fits(&[s.len() + 40 * count + 256, 8 * count, 2 * count + 1])?;
        let mut t = vec![0; s.len() + 40 * count + 256];
        loop {
            let code = k::forma_parse(
                s,
                &mut vec![0; 6 * count],
                &mut vec![0; s.len() + 1],
                &mut vec![0; s.len().max(48)],
                &mut t,
            )
            .unwrap();
            if code >> 32 == 2 {
                fits(&[2 * t.len()])?;
                t.resize(2 * t.len(), 0);
                continue;
            }
            t.truncate(low(code));
            if code >> 32 == 1 {
                return Err(diagnostics(&t));
            }
            assert_eq!(code >> 32, 0);
            break;
        }
        let roles = role_table(vocab);
        let mut rows = vec![0; 8 * count];
        let mut heads = vec![0; 2 * count + 1];
        let used = k::forma_edit_names(&t, &roles, &mut heads, &mut rows).unwrap();
        rows.truncate(8 * used as usize);
        let names = rows
            .chunks_exact(8)
            .map(|r| Declaration {
                name: At {
                    value: Reader(&t[r[0] as usize..]).text(),
                    line: r[1],
                    col: r[2],
                },
                kind: r[3],
                ranged: r[4],
            })
            .collect();
        Ok(Self {
            t,
            roles,
            heads,
            rows,
            names,
        })
    }
    /// Resolve one qualified or bare name.
    pub fn resolve(&self, name: &str) -> Result<&Declaration, Vec<Diagnostic>> {
        fits(&[self.t.len() + self.rows.len() * 6 + name.len() + 256])?;
        let mut err = vec![0; self.t.len() + self.rows.len() * 6 + name.len() + 256];
        let x = k::forma_edit_resolve(
            &self.t,
            &self.roles,
            name.as_bytes(),
            &self.heads,
            &self.rows,
            &mut err,
        )
        .unwrap();
        if x >> 32 == 0 {
            Ok(&self.names[x as usize])
        } else {
            Err(diagnostics(&err[..low(x)]))
        }
    }
}

fn text(d: &mut Vec<u8>, s: &str) {
    string(d, s);
}
fn projection(
    src: &str,
    vocab: &Vocab,
    params: &crate::params::Params,
) -> Result<Parts, Vec<Diagnostic>> {
    let d = crate::params::defaults(crate::params::laid(&crate::parse(src)?, params));
    let f = crate::check_design(d, vocab)?;
    let mut loan = Parts::default();
    loan.tag(word(f.tokens.len()));
    for t in f.tokens {
        loan.tag(word(t.values.len()));
        for v in t.values {
            let r = Parts::loan(&Some(v));
            loan.tag(word(r.shape.len()));
            loan.shape.extend(r.shape);
            loan.numbers.extend(r.numbers)
        }
    }
    loan.tag(word(f.icons.len()));
    for icon in f.icons {
        loan.opt(&icon.sf);
        loan.opt(&icon.material);
        loan.opt(&icon.svg)
    }
    Ok(loan)
}

// A request can return one staged segment or decline a speculative
// batch. Keep every loan private until the last provider has replied.
fn drive(
    src: &str,
    ops: &[Op],
    vocab: &Vocab,
    params: &crate::params::Params,
    mode: u32,
) -> Result<Option<(Edited, usize)>, Vec<Diagnostic>> {
    let p = packet(ops);
    let roles = role_table(vocab);
    let mut text = src.to_owned();
    let mut loans = Vec::new();
    let mut start = 0;
    let mut single = false;
    let mut grow = 1usize;
    loop {
        let s = text.as_bytes();
        fits(&[s.len(), p.len()])?;
        let rows = k::forma_lines(s, &mut []).unwrap() as usize;
        let n = (s.len() + p.len() + 256)
            .checked_mul(grow)
            .unwrap_or(usize::MAX);
        fits(&[n + 4 * s.len(), n + 40 * rows, 6 * rows])?;
        let mut scan = vec![0; 6 * rows];
        let mut words = vec![0; n];
        let mut tape = vec![0; n + 40 * rows];
        let mut tmp = vec![0; n];
        let mut buf = vec![0; n];
        let mut dst = vec![0; n];
        let mut inv = vec![0; n + 4 * s.len()];
        let mut err = vec![0; n];
        let mut res = [0; 7];
        let status = if mode == 1 {
            k::forma_undo(
                s, &p, &roles, start, &mut scan, &mut words, &mut tmp, &mut tape, &mut buf,
                &mut dst, &mut inv, &mut err, &mut res,
            )
        } else {
            k::forma_apply_all_with(
                s, &p, &roles, start, mode, single, &mut scan, &mut words, &mut tmp, &mut tape,
                &mut buf, &mut dst, &mut inv, &mut err, &mut res,
            )
        }
        .unwrap();
        match status {
            0 => {}
            1 => return Err(diagnostics(&err[..res[3] as usize])),
            2 => {
                grow = grow.saturating_mul(2);
                continue;
            }
            6 => return Ok(None),
            7 => {
                assert!(!single);
                single = true;
                continue;
            }
            _ => panic!("invalid edit request {status}"),
        }
        dst.truncate(res[2] as usize);
        let next = String::from_utf8(dst).unwrap();
        if res[5] != 0 {
            let before = projection(&text, vocab, params);
            let after = projection(&next, vocab, params);
            let (a, b) = (before?, after?);
            let e =
                k::forma_edit_settle(&a.shape, &b.shape, &a.numbers, &b.numbers, &mut err).unwrap();
            if e != 0 {
                return Err(diagnostics(&err[..e as usize]));
            }
        }
        if res[6] != 0 {
            if params.is_empty() {
                crate::check(&next, vocab)?;
            } else {
                crate::check_design(crate::params::laid(&crate::parse(&next)?, params), vocab)?;
            }
        }
        if res[4] != 0 {
            loans.push(Some(restore(&inv[..res[4] as usize])));
        }
        text = next;
        start = u32::try_from(res[0]).unwrap();
        if res[1] == 0 || mode >= 4 {
            let mut order = vec![0; loans.len()];
            assert!(k::forma_edit_publish(word(loans.len()), &mut order).unwrap());
            let inverse = order
                .into_iter()
                .map(|id| loans[id as usize].take().unwrap())
                .collect();
            return Ok(Some((Edited { text, inverse }, start as usize)));
        }
        single = false;
        grow = 1;
    }
}
/// Apply one edit.
pub fn apply(src: &str, op: &Op, vocab: &Vocab) -> Result<Edited, Vec<Diagnostic>> {
    apply_all(src, std::slice::from_ref(op), vocab)
}
/// Apply an ordered batch.
pub fn apply_all(src: &str, ops: &[Op], vocab: &Vocab) -> Result<Edited, Vec<Diagnostic>> {
    apply_all_with(src, ops, vocab, &crate::params::NONE)
}
/// Apply and check against the application's parameters.
pub fn apply_all_with(
    src: &str,
    ops: &[Op],
    vocab: &Vocab,
    params: &crate::params::Params,
) -> Result<Edited, Vec<Diagnostic>> {
    Ok(drive(src, ops, vocab, params, 0)?.unwrap().0)
}
/// Apply an inverse.
pub fn undo(src: &str, ops: &[Op], vocab: &Vocab) -> Result<Edited, Vec<Diagnostic>> {
    Ok(drive(src, ops, vocab, &crate::params::NONE, 1)?.unwrap().0)
}
pub(crate) fn stepped(src: &str, ops: &[Op], vocab: &Vocab) -> Result<String, Vec<Diagnostic>> {
    Ok(drive(src, ops, vocab, &crate::params::NONE, 2)?
        .unwrap()
        .0
        .text)
}
pub(crate) fn stepped_all(src: &str, ops: &[Op], vocab: &Vocab) -> Result<String, Vec<Diagnostic>> {
    Ok(drive(src, ops, vocab, &crate::params::NONE, 3)?
        .unwrap()
        .0
        .text)
}
#[cfg(test)]
mod batch;
