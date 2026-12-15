use contract_syntax::IdCarrier;
use contract_types::{Shapes, Ty};

#[derive(Default)]
pub struct Terms {
    pub data: Vec<u8>,
    pub nodes: Vec<u32>,
    pub edges: Vec<u32>,
    pub shapes: Vec<u32>,
    pub fields: Vec<u32>,
}

fn index(x: usize) -> u32 {
    u32::try_from(x).unwrap()
}

impl Terms {
    fn name(&mut self, name: &str) -> [u32; 2] {
        let start = index(self.data.len());
        self.data.extend_from_slice(name.as_bytes());
        [start, index(self.data.len())]
    }
    pub fn ty(&mut self, ty: &Ty) -> u32 {
        let mut edges = Vec::new();
        let mut name = [0; 2];
        let tag = match ty {
            Ty::Enum(items) => {
                for s in items {
                    edges.extend(self.name(s));
                }
                0
            }
            Ty::Id(s, carrier) => {
                name = self.name(s);
                match carrier {
                    IdCarrier::Number => 1,
                    IdCarrier::String => 2,
                }
            }
            Ty::TaggedEnum(s) => {
                name = self.name(s);
                3
            }
            Ty::Number => 4,
            Ty::String => 5,
            Ty::Bool => 6,
            Ty::Unit => 7,
            Ty::Option(t) => {
                edges.push(self.ty(t));
                8
            }
            Ty::List(t) => {
                edges.push(self.ty(t));
                9
            }
            Ty::BoundedList(t, n) => {
                edges.extend([self.ty(t), *n]);
                10
            }
            Ty::Record(s) => {
                name = self.name(s);
                11
            }
            Ty::Action(ts) => {
                for t in ts.iter().flatten() {
                    edges.push(self.ty(t));
                }
                12
            }
            Ty::Unknown => 13,
        };
        let start = index(self.edges.len());
        self.edges.extend(edges);
        let at = index(self.nodes.len());
        self.nodes
            .extend([tag, name[0], name[1], start, index(self.edges.len())]);
        at
    }

    pub fn definitions(&mut self, s: &Shapes) {
        for (name, fields) in &s.map {
            let [a, b] = self.name(name);
            let start = index(self.fields.len());
            for (key, t) in fields {
                let [x, y] = self.name(key);
                let child = self.ty(t);
                self.fields.extend([0, 0, x, y, child]);
            }
            self.shapes
                .extend([11, a, b, start, index(self.fields.len())]);
        }
        for (name, variants) in &s.tagged_enums {
            let [a, b] = self.name(name);
            let start = index(self.fields.len());
            for (variant, fields) in variants {
                let [u, v] = self.name(variant);
                self.fields.extend([u, v, 0, 0, u32::MAX]);
                for (key, t) in fields {
                    let [x, y] = self.name(key);
                    let child = self.ty(t);
                    self.fields.extend([u, v, x, y, child]);
                }
            }
            self.shapes
                .extend([3, a, b, start, index(self.fields.len())]);
        }
    }
}
