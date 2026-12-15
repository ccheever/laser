use contract_syntax::IdCarrier;
use contract_types::Ty;

#[derive(Default)]
pub struct Types {
    pub rows: Vec<u32>,
    pub names: Vec<u32>,
    pub text: Vec<u8>,
}

impl Types {
    fn name(&mut self, s: &str) -> u32 {
        let id = self.names.len() / 2;
        self.names.extend([self.text.len() as u32, s.len() as u32]);
        self.text.extend(s.as_bytes());
        id as u32
    }
    pub fn add(&mut self, t: &Ty) -> u32 {
        let row = match t {
            Ty::Enum(v) => {
                let first = self.names.len() as u32 / 2;
                for s in v {
                    self.name(s);
                }
                [0, first, v.len() as u32, 0]
            }
            Ty::Id(s, c) => [1, self.name(s), 0, matches!(c, IdCarrier::Number) as u32],
            Ty::TaggedEnum(s) => [2, self.name(s), 0, 0],
            Ty::Number => [3, 0, 0, 0],
            Ty::String => [4, 0, 0, 0],
            Ty::Bool => [5, 0, 0, 0],
            Ty::Unit => [6, 0, 0, 0],
            Ty::Option(t) => [7, self.add(t), 0, 0],
            Ty::List(t) => [8, self.add(t), 0, 0],
            Ty::BoundedList(t, n) => [9, self.add(t), 0, *n],
            Ty::Record(s) => [10, self.name(s), 0, 0],
            Ty::Action(_) => [11, u32::MAX, 0, 0],
            Ty::Unknown => [12, 0, 0, 0],
        };
        let id = self.rows.len() / 4;
        self.rows.extend(row);
        id as u32
    }
}
