use crate::{
    design::{Edit, Scrub, Token},
    pack::{Wire, word},
};
impl Wire {
    pub fn optional(&mut self, v: Option<&str>) {
        if let Some(s) = v {
            self.blob(s.as_bytes());
        } else {
            self.words(&[u32::MAX]);
        }
    }
    pub fn tokens(&mut self, rows: &[Token]) {
        self.words(&[word(rows.len())]);
        for r in rows {
            self.blob(r.name.as_bytes());
            self.blob(r.value.as_bytes());
            self.words(&[word(r.slices.len())]);
            for s in &r.slices {
                self.blob(s.as_bytes());
            }
        }
    }
    pub fn edit(&mut self, e: &Edit) {
        self.blob(e.structure.as_bytes());
        self.optional(e.base.as_deref());
        self.blob(e.design.as_bytes());
        self.tokens(&e.tokens);
        if let Some(s) = &e.scrub {
            self.blob(s.id.as_bytes());
            self.0.extend(s.rev.to_le_bytes());
            self.optional(s.run.as_deref());
        } else {
            self.optional(None);
        }
    }
    pub fn age(&mut self, s: &Scrub, last: &Scrub, retired: &[String]) {
        self.0.extend(s.rev.to_le_bytes());
        self.0.extend(last.rev.to_le_bytes());
        self.blob(s.id.as_bytes());
        self.blob(last.id.as_bytes());
        self.optional(s.run.as_deref());
        self.optional(last.run.as_deref());
        for v in retired {
            self.blob(v.as_bytes());
        }
    }
}
