use super::*;
use contract_syntax::*;
use std::collections::BTreeSet;
impl Doc {
    pub fn read(c: &Component, expr: &Expr) -> Self {
        let mut d = Doc::new();
        d.open(255, "", c.span);
        d.component(5, c);
        d.open(95, "", expr.span());
        d.expr(expr);
        d.close();
        d.close();
        d
    }
    fn effect(&mut self, e: &EffectFootprint) {
        let at = Span::point(1, 1);
        for s in &e.owned_slots {
            self.leaf(97, s, at)
        }
        for s in e.read_shared.iter().chain(&e.write_shared) {
            self.leaf(98, s, at)
        }
    }
    pub fn isolated(e: &EffectFootprint) -> Self {
        let mut d = Doc::new();
        d.open(96, "", Span::point(1, 1));
        d.effect(e);
        d.close();
        d
    }
    pub fn local(f: &ProgramFootprints, r: &BTreeSet<String>) -> Self {
        let mut d = Doc::new();
        let at = Span::point(1, 1);
        d.open(255, "", at);
        for s in r {
            d.leaf(95, s, at)
        }
        for (s, e) in &f.components {
            d.open(96, s, at);
            d.effect(e);
            d.close()
        }
        d.close();
        d
    }
    fn action_fp(&mut self, tag: u8, name: &str, a: &ActionFootprint) {
        let bytes=u64::try_from(a.visited).unwrap().to_le_bytes();
        let at = Span::point(u32::from_le_bytes(bytes[..4].try_into().unwrap()),u32::from_le_bytes(bytes[4..].try_into().unwrap()));
        self.open(tag, name, at);
        for reason in &a.unresolved {
            self.leaf(101, reason, at)
        }
        for (slot, chain) in &a.writes {
            self.open(99, slot, at);
            for link in chain {
                self.leaf(100, link, at)
            }
            self.close()
        }
        self.close()
    }
    pub fn frame(f: &ProgramFootprints, k: &PropertyKind, r: &[String]) -> Self {
        let mut d = Doc::new();
        let at = Span::point(1, 1);
        d.open(255, "", at);
        match k {
            PropertyKind::Clock => d.leaf(102, "", at),
            PropertyKind::After(n) => d.leaf(103, n, at),
            _ => d.leaf(90, "", at),
        }
        for s in r {
            d.leaf(94, s, at)
        }
        for (s, a) in &f.actions {
            d.action_fp(20, s, a)
        }
        d.action_fp(96, "", &f.clock);
        d.close();
        d
    }
}
