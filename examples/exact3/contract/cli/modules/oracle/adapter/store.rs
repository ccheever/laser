use contract_syntax::{TypeExpr as T, IdCarrier};

pub const NONE: u32 = u32::MAX;

#[derive(Default)]
pub struct Doc {
    pub bytes: Vec<u8>,
    pub rows: Vec<u32>,
    pub edges: Vec<u32>,
    pub cells: Vec<u64>,
}

impl Doc {
    pub fn row(&mut self, kind:u32, tag:u32, fields:&[u32]) -> u32 {
        let id=self.rows.len()/4;
        self.rows.extend([kind,tag,self.cells.len() as u32,fields.len() as u32]);
        self.cells.extend(fields.iter().map(|x|*x as u64));
        id as u32
    }
    pub fn text(&mut self, s:&str) -> u32 {
        let id=self.rows.len()/4;
        self.rows.extend([0,0,self.bytes.len() as u32,s.len() as u32]);
        self.bytes.extend(s.as_bytes());
        id as u32
    }
    pub fn list(&mut self, items:&[u32]) -> u32 {
        let id=self.rows.len()/4;
        self.rows.extend([0,2,self.edges.len() as u32,items.len() as u32]);
        self.edges.extend(items);
        id as u32
    }
    pub fn map<A>(&mut self, items:&[A],mut f:impl FnMut(&mut Self,&A)->u32)->u32 {
        let ids:Vec<_>=items.iter().map(|x|f(self,x)).collect();
        self.list(&ids)
    }
    pub fn ty(&mut self,t:&T) -> u32 {
        let at=NONE;
        let (tag, fields)=match t {
            T::Enum(v,_) => (0,vec![self.map(v,|d,s|d.text(s)),at]),
            T::Id(s,k,_) => (1,vec![self.text(s),u32::from(*k==IdCarrier::Number),at]),
            T::Named(s,_) => (2,vec![self.text(s),at]),
            T::Option(t,_) => (3,vec![self.ty(t),at]),
            T::List(t,_) => (4,vec![self.ty(t),at]),
            T::BoundedList(t,n,_) => (5,vec![self.ty(t),n.get(),at]),
            T::Action(ps,_) => (6,vec![ps.as_ref().map_or(NONE,|v|self.map(v,Self::ty)),at]),
            T::Infer(_) => (7,vec![at]),
        };
        self.row(38,tag,&fields)
    }
}
impl Doc {
    pub fn field(&mut self,f:&contract_syntax::Field)->u32 {
        let name=self.text(&f.name);
        let ty=self.ty(&f.ty);
        self.row(37,0,&[name,ty,NONE])
    }
    pub fn shape(&mut self,s:&contract_syntax::ShapeDecl)->u32 {
        let name=self.text(&s.name);
        let fields=self.map(&s.fields,Self::field);
        self.row(33,0,&[name,fields,NONE])
    }
}
