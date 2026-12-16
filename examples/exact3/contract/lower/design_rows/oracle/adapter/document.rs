use super::{k, word};
use contract_syntax::*;

#[derive(Default)]
struct Input {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    kinds: Vec<u8>,
    edges: Vec<u32>,
    bytes: Vec<u8>,
}
impl Input {
    fn row(&mut self, kind: u32, tag: u32, payload: &[u64]) -> u64 {
        let id = word(self.rows.len() / 4);
        self.rows.extend([
            kind,
            tag,
            word(self.cells.len()),
            word(self.cells.len() + payload.len()),
        ]);
        self.cells.extend(payload);
        u64::from(id)
    }
    fn list(&mut self, ids: &[u32]) -> u64 {
        let id = word(self.kinds.len());
        self.kinds.push(1);
        self.ranges
            .extend([word(self.edges.len()), word(self.edges.len() + ids.len())]);
        self.edges.extend(ids);
        u64::from(id)
    }
}
trait Wire {
    fn write(&self, w: &mut Input) -> u64;
}
impl Wire for String {
    fn write(&self, w: &mut Input) -> u64 {
        let id = word(w.kinds.len());
        w.kinds.push(0);
        w.ranges
            .extend([word(w.bytes.len()), word(w.bytes.len() + self.len())]);
        w.bytes.extend(self.as_bytes());
        u64::from(id)
    }
}
impl Wire for Span {
    fn write(&self, w: &mut Input) -> u64 {
        w.row(
            2,
            0,
            &[self.line, self.col, self.end_col, self.source_id, 0].map(u64::from),
        )
    }
}
impl<T: Wire> Wire for Vec<T> {
    fn write(&self, w: &mut Input) -> u64 {
        let ids = self
            .iter()
            .map(|item| u32::try_from(item.write(w)).unwrap())
            .collect::<Vec<_>>();
        w.list(&ids)
    }
}
impl<T: Wire> Wire for Option<T> {
    fn write(&self, w: &mut Input) -> u64 {
        self.as_ref().map_or(u64::from(u32::MAX), |t| t.write(w))
    }
}
impl<T: Wire> Wire for Box<T> {
    fn write(&self, w: &mut Input) -> u64 {
        self.as_ref().write(w)
    }
}
impl Wire for f64 {
    fn write(&self, _: &mut Input) -> u64 {
        self.to_bits()
    }
}
impl Wire for bool {
    fn write(&self, _: &mut Input) -> u64 {
        u64::from(*self)
    }
}
impl Wire for u32 {
    fn write(&self, _: &mut Input) -> u64 {
        u64::from(*self)
    }
}
impl Wire for std::num::NonZeroU32 {
    fn write(&self, _: &mut Input) -> u64 {
        u64::from(self.get())
    }
}

// Project only the styles namespace read by Fonts::of. Preserve the
// original Rust loans, including private expression IDs, by node ID.
pub(super) fn project(file: &File) -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<&Attr>) {
    let mut w = Input::default();
    let absent = u64::from(u32::MAX);
    let empty = w.list(&[]);
    let expressions = w.row(17, 0, &[empty]);
    let names = w.row(
        16,
        0,
        &[empty, empty, empty, empty, expressions, absent, absent],
    );
    let mut styles = vec![];
    let mut loans = std::collections::BTreeMap::new();
    for s in &file.styles {
        let name = s.name.write(&mut w);
        let base = s.base.write(&mut w);
        let params = s.params.write(&mut w);
        let mut attrs = vec![];
        for a in &s.attrs {
            let id = u32::try_from(a.write(&mut w)).unwrap();
            attrs.push(id);
            loans.insert(id, a);
        }
        let attrs = w.list(&attrs);
        let reduced = s.reduced_motion.write(&mut w);
        let span = s.span.write(&mut w);
        styles.push(
            u32::try_from(w.row(29, 0, &[name, base, params, attrs, reduced, span])).unwrap(),
        );
    }
    let mut fields = [empty; 29];
    fields[0] = names;
    for i in [1, 15, 16, 27] {
        fields[i] = absent;
    }
    fields[7] = w.list(&styles);
    w.row(20, 0, &fields);
    let mut text = vec![0; w.bytes.len()];
    let mut decl = vec![0; styles.len() * 3];
    let mut pairs = vec![0; loans.len() * 2];
    let count = k::cl_rows_document(
        &w.rows, &w.cells, &w.ranges, &w.kinds, &w.edges, &w.bytes, &mut text, &mut decl,
        &mut pairs,
    )
    .unwrap();
    assert_eq!(count, word(loans.len() + 1));
    text.truncate(decl.chunks_exact(3).last().map_or(0, |r| r[0] as usize));
    let values = pairs
        .chunks_exact(2)
        .map(|p| {
            let first = w.rows[p[0] as usize * 4 + 2] as usize;
            assert_eq!(w.cells[first + 1], u64::from(p[1]));
            loans[&p[0]]
        })
        .collect();
    (text, decl, (0..word(loans.len())).collect(), values)
}
