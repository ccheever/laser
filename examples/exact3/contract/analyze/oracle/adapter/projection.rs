use super::{generated::ffi, growth::next_loan, pack::Packet};
use contract_syntax::{Span, TypeExpr};
use contract_types::Ty;

#[derive(Default)]
pub struct SpanIds(Vec<u32>);
impl SpanIds {
    pub fn id(&mut self, at: Span, spans: &mut Vec<Span>) -> u32 {
        loop {
            let id =
                ffi::cp_intern(at.line, at.col, at.end_col, at.source_id, &mut self.0).unwrap();
            if id != u32::MAX {
                if id as usize == spans.len() {
                    spans.push(at);
                }
                return id;
            }
            self.0.resize(next_loan(self.0.len().max(16)).unwrap(), 0);
        }
    }
}
fn render(mode: u32, b: Packet) -> String {
    let mut w = vec![0; b.p.len()];
    let mut dst = vec![0; 64];
    loop {
        let n = ffi::cp_project(
            mode, &b.p, &b.cells, &b.ranges, &b.edges, &b.text, &mut w, &mut dst,
        )
        .unwrap();
        if n == u32::MAX {
            dst.resize(next_loan(dst.len()).unwrap(), 0);
            continue;
        }
        assert!(n as usize <= dst.len());
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
pub fn checked(t: &Ty, param: bool) -> String {
    let mut b = Packet::default();
    b.ty(t);
    render(param as u32, b)
}
pub fn syntax(t: &TypeExpr) -> String {
    let mut b = Packet::default();
    b.syntax(t);
    render(2, b)
}
pub fn number(n: f64) -> String {
    render(
        3,
        Packet {
            cells: vec![n.to_bits()],
            ..Packet::default()
        },
    )
}
pub fn boolean(n: bool) -> String {
    render(
        4,
        Packet {
            cells: vec![n as u64],
            ..Packet::default()
        },
    )
}
