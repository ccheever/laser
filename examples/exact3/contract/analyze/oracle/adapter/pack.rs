use contract_syntax::{IdCarrier, TypeExpr};
use contract_types::Ty;

#[derive(Default)]
pub struct Packet {
    pub p: Vec<u32>,
    pub cells: Vec<u64>,
    pub ranges: Vec<u32>,
    pub edges: Vec<u32>,
    pub text: Vec<u8>,
}
pub fn size(n: usize) -> u32 {
    n.try_into().unwrap()
}
impl Packet {
    fn ty_row(&mut self, tag: u32, n: u32, name: &str) {
        self.p
            .extend([tag, n, size(self.text.len()), size(name.len())]);
        self.text.extend(name.as_bytes())
    }
    pub fn ty(&mut self, t: &Ty) {
        use Ty::*;
        match t {
            Enum(ns) => {
                self.ty_row(0, size(ns.len()), "");
                for n in ns {
                    self.ty_row(13, 0, n)
                }
            }
            Id(name, c) => return self.ty_row(1, (*c == IdCarrier::Number) as u32, name),
            TaggedEnum(n) => return self.ty_row(2, 0, n),
            Number => return self.ty_row(3, 0, ""),
            String => return self.ty_row(4, 0, ""),
            Bool => return self.ty_row(5, 0, ""),
            Unit => return self.ty_row(6, 0, ""),
            Option(child) => {
                self.ty_row(7, 0, "");
                self.ty(child)
            }
            List(child) => {
                self.ty_row(8, 0, "");
                self.ty(child)
            }
            BoundedList(child, n) => {
                self.ty_row(9, *n, "");
                self.ty(child)
            }
            Record(name) => return self.ty_row(10, 0, name),
            Action(None) => return self.ty_row(11, u32::MAX, ""),
            Action(Some(args)) => {
                self.ty_row(11, size(args.len()), "");
                for arg in args {
                    self.ty(arg)
                }
            }
            Unknown => return self.ty_row(12, 0, ""),
        }
        self.ty_row(14, 0, "")
    }
    fn range(&mut self, a: usize, b: usize) -> u32 {
        let id = size(self.ranges.len() / 2);
        self.ranges.extend([size(a), size(b)]);
        id
    }
    pub fn list(&mut self, ns: Vec<u32>) -> u32 {
        let at = self.edges.len();
        self.edges.extend(ns);
        self.range(at, self.edges.len())
    }
    fn word(&mut self, n: &str) -> u32 {
        let at = self.text.len();
        self.text.extend(n.as_bytes());
        self.range(at, self.text.len())
    }
    pub fn row(&mut self, kind: u32, tag: u32, fields: &[u32]) -> u32 {
        let id = size(self.p.len() / 4);
        let lo = size(self.cells.len());
        self.cells.extend(fields.iter().copied().map(u64::from));
        self.p.extend([kind, tag, lo, size(self.cells.len())]);
        id
    }
    pub fn syntax(&mut self, t: &TypeExpr) -> u32 {
        use TypeExpr::*;
        let (tag, fields) = match t {
            Enum(ns, _) => {
                let ids = ns.iter().map(|n| self.word(n)).collect();
                (0, vec![self.list(ids), 0])
            }
            Id(n, c, _) => (1, vec![self.word(n), (*c == IdCarrier::Number) as u32, 0]),
            Named(n, _) => (2, vec![self.word(n), 0]),
            Option(c, _) => (3, vec![self.syntax(c), 0]),
            List(c, _) => (4, vec![self.syntax(c), 0]),
            BoundedList(c, n, _) => (5, vec![self.syntax(c), n.get(), 0]),
            Action(None, _) => (6, vec![u32::MAX, 0]),
            Action(Some(args), _) => {
                let ids = args.iter().map(|a| self.syntax(a)).collect();
                (6, vec![self.list(ids), 0])
            }
            Infer(_) => (7, vec![0]),
        };
        self.row(38, tag, &fields)
    }
}
