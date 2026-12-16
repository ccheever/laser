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
// A count K reads as a 32-bit word: K refuses a larger one.
fn word(n: usize) -> Result<u32, Vec<Diagnostic>> {
    fits(&[n])?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}
// A buffer K writes into is at most a K slice: K asks for more with
// status 2 and refuses only what cannot fit one slice.
fn cap(n: usize) -> usize {
    n.min(u32::MAX as usize)
}
/// The longest part of a field lent to K at once. A name or value of
/// any length reaches K in parts of at most this many bytes. The
/// generated-input probe lowers it to split short fields.
pub(crate) static PART: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(u32::MAX as usize);
fn part() -> usize {
    PART.load(std::sync::atomic::Ordering::Relaxed).max(1)
}
fn parts(s: &[u8], size: usize) -> impl Iterator<Item = (u64, &[u8])> {
    s.chunks(size)
        .enumerate()
        .map(move |(i, c)| (u64::try_from(i * size).unwrap_or(u64::MAX), c))
}
fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}
// The first bytes of a name that a refusal can quote: Rust keeps 1024.
fn head(s: &[u8]) -> &[u8] {
    &s[..s.len().min(1024)]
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

// The role table is lent whole; the name in parts.
fn role_of(data: &[u8], count: usize, name: &[u8], state: &mut Vec<u8>) -> u32 {
    state.clear();
    state.resize(count + 1, 0);
    for (at, part) in parts(name, part()) {
        assert!(k::forma_edit_role_part(data, part, at, state).unwrap());
    }
    k::forma_edit_role_done(data, wide(name.len()), state).unwrap()
}
pub(crate) fn role_key(roles: &[(String, bool)], name: &str) -> Option<String> {
    let data = role_bytes(roles.iter().map(|(s, b)| (s.as_str(), *b)));
    let id = role_of(&data, roles.len(), name.as_bytes(), &mut vec![]);
    roles.get(id as usize).map(|r| r.0.clone())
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
    fits(&[data.len(), names.len()])?;
    let name = name.as_bytes();
    let role = role_of(&data, roles.len(), name, &mut vec![]);
    let mut state = vec![0; design.tokens.len()];
    for (at, part) in parts(name, part()) {
        assert!(k::forma_edit_lookup_part(&names, part, at, &mut state).unwrap());
    }
    let mut err = vec![0; 2048];
    let x = k::forma_edit_lookup_done(&names, &data, head(name), wide(name.len()), role, &state, &mut err)
        .unwrap();
    assert!(x >> 32 < 2, "K needs no more than 2048 bytes for a refusal");
    if x >> 32 == 0 {
        Ok(x as usize)
    } else {
        Err(diagnostics(&err[..low(x)]))
    }
}
// K writes `key=value` piece by piece, each piece at most twice its part.
pub(crate) fn meta_word(key: &str, value: &str) -> String {
    let mut bare = true;
    // Parts of at most 16 MiB keep the piece buffer small; an escaped
    // part is at most twice its size.
    let size = (part() / 2).clamp(1, 1 << 24);
    for (_, part) in parts(value.as_bytes(), size) {
        bare = k::forma_edit_meta_bare(part, bare).unwrap();
    }
    let mut out = Vec::new();
    let mut piece = vec![0; 2 * key.len().max(value.len()).min(size) + 2];
    let mut put = |part: &[u8], step: u32| {
        let n = k::forma_edit_meta_piece(part, step, bare, &mut piece).unwrap();
        assert!(n != u32::MAX, "K writes a piece within twice its part");
        out.extend_from_slice(&piece[..n as usize]);
    };
    for (_, part) in parts(key.as_bytes(), size) {
        put(part, 0);
    }
    put(b"", 1);
    for (_, part) in parts(value.as_bytes(), size) {
        put(part, 2);
    }
    put(b"", 3);
    String::from_utf8(out).unwrap()
}
pub(crate) fn valid(op: &Op) -> Result<(), Vec<Diagnostic>> {
    let p = packet(std::slice::from_ref(op));
    fits(&[p.len()])?;
    let n = cap(p.len() + 256);
    let mut err = vec![0; n];
    let e = k::forma_edit_valid(&p, 0, &mut vec![0; n], &mut vec![0; n], &mut err).unwrap();
    assert!(e != u32::MAX, "K validates a packet the adapter wrote");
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
        fits(&[name.len() + 256])?;
        let mut err = vec![0; name.len() + 256];
        let v = value.as_bytes();
        match k::forma_edit_declare(
            name.as_bytes(),
            &v[..v.len().min(8)],
            wide(v.len()),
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
        let mut t = vec![0; cap(s.len() + 40 * count + 256)];
        loop {
            let code = k::forma_parse(
                s,
                &mut vec![0; cap(6 * count)],
                &mut vec![0; cap(s.len() + 1)],
                &mut vec![0; cap(s.len().max(48))],
                &mut t,
            )
            .unwrap();
            if code >> 32 == 2 {
                fits(&[t.len() + 1])?;
                t.resize(cap(2 * t.len()), 0);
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
        let mut rows = vec![0; cap(8 * count)];
        let mut heads = vec![0; cap(2 * count + 1)];
        let used = k::forma_edit_names(&t, &roles, &mut heads, &mut rows).unwrap();
        if used == u32::MAX {
            // More declarations than rows of one K slice.
            return Err(fits(&[usize::MAX]).unwrap_err());
        }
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
    // K keeps the first 1024 bytes of a refusal's words: 2048 suffice.
    // A name longer than one part is read in parts.
    pub fn resolve(&self, name: &str) -> Result<&Declaration, Vec<Diagnostic>> {
        let mut err = vec![0; 2048];
        let q = name.as_bytes();
        let x = if q.len() <= part() {
            k::forma_edit_resolve(&self.t, &self.roles, q, &self.heads, &self.rows, &mut err)
        } else {
            let mut state = vec![0; self.roles.len() + 1];
            let mut flags = vec![0; self.rows.len() / 8 + 1];
            for (at, part) in parts(q, part()) {
                assert!(k::forma_edit_resolve_part(
                    &self.t, &self.roles, part, at, &self.rows, &mut flags, &mut state
                )
                .unwrap());
            }
            k::forma_edit_resolve_done(
                &self.t, &self.roles, head(q), wide(q.len()), &self.rows, &flags, &state, &mut err,
            )
        }
        .unwrap();
        assert!(x >> 32 < 2, "K needs no more than 2048 bytes for a refusal");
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
    loan.tag(word(f.tokens.len())?);
    for t in f.tokens {
        loan.tag(word(t.values.len())?);
        for v in t.values {
            let r = Parts::loan(&Some(v));
            loan.tag(word(r.shape.len())?);
            loan.shape.extend(r.shape);
            loan.numbers.extend(r.numbers)
        }
    }
    loan.tag(word(f.icons.len())?);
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
        let n = (s.len() + p.len() + 256).saturating_mul(grow);
        let mut scan = vec![0; cap(6 * rows)];
        let mut words = vec![0; cap(n)];
        let mut tape = vec![0; cap(n.saturating_add(40 * rows))];
        let mut tmp = vec![0; cap(n)];
        let mut buf = vec![0; cap(n)];
        let mut dst = vec![0; cap(n)];
        let mut inv = vec![0; cap(n.saturating_add(4 * s.len()))];
        let mut err = vec![0; cap(n)];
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
            // Every buffer at a K slice's size and still short: what
            // K writes does not fit one slice, and K refuses it.
            2 if cap(n) == u32::MAX as usize => return Err(fits(&[usize::MAX]).unwrap_err()),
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
            assert!(k::forma_edit_publish(word(loans.len())?, &mut order).unwrap());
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
