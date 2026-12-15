use contract_types::{Shapes, Ty};

#[derive(Default)]
pub(crate) struct Schema {
    pub data: Vec<u8>,
    pub nodes: Vec<u32>,
}
impl Schema {
    fn text(&mut self, s: &str) -> u32 {
        let start = u32::try_from(self.data.len()).unwrap();
        self.data
            .extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        self.data.extend(s.as_bytes());
        start
    }

    fn put(&mut self, t: &Ty) -> u32 {
        let id = u32::try_from(self.nodes.len()).unwrap();
        let kind = super::wire::ty_bytes(t)[0];
        self.nodes.extend([kind as u32, 0]);
        let payload = match t {
            Ty::List(child) | Ty::Option(child) | Ty::BoundedList(child, _) => self.put(child),
            Ty::Record(name) => self.text(name),
            _ => 0,
        };
        self.nodes[id as usize + 1] = payload;
        id
    }

    pub fn from(ty: &Ty, shapes: &Shapes) -> Self {
        let mut s = Self::default();
        s.nodes.push(u32::try_from(shapes.map.len()).unwrap());
        s.nodes.resize(1 + shapes.map.len() * 3, 0);
        s.put(ty);
        for (i, (name, fields)) in shapes.map.iter().enumerate() {
            let at = s.nodes.len();
            s.nodes[1 + i * 3] = s.text(name);
            s.nodes[2 + i * 3] = u32::try_from(at).unwrap();
            s.nodes[3 + i * 3] = u32::try_from(fields.len()).unwrap();
            s.nodes.resize(at + fields.len() * 2, 0);
            for (j, (field, t)) in fields.iter().enumerate() {
                s.nodes[at + j * 2] = s.text(field);
                s.nodes[at + j * 2 + 1] = s.put(t);
            }
        }
        s
    }
}
