use contract_syntax::*;
pub struct Doc {
    pub data: Vec<u8>,
    pub spans: Vec<Span>,
    parent: u32,
}
impl Doc {
    pub fn new() -> Self {
        Self { data:vec![0], spans:vec![Span::point(1,1)],parent:0 }
    }
    pub fn open(&mut self,t:u8,s:&str,at:Span) {
        let offset=u32::try_from(self.data.len()).unwrap();
        let id=self.spans.iter().position(|v| *v==at).unwrap_or_else(||{
            self.spans.push(at); self.spans.len()-1
        });
        self.data.push(t);
        for n in [self.parent,0,id as u32,at.line,s.len().try_into().unwrap()] {
            self.data.extend(n.to_le_bytes());
        }
        self.data.extend(s.as_bytes());
        self.parent=offset;
    }
    pub fn close(&mut self) {
        let size=u32::try_from(self.data.len()).unwrap();
        let i=self.parent as usize+1;
        self.data[i+4..i+8].copy_from_slice(&size.to_le_bytes());
        self.parent=u32::from_le_bytes(self.data[i..i+4].try_into().unwrap());
    }
    pub fn leaf(&mut self,t:u8,s:&str,at:Span) {self.open(t,s,at);self.close()}
    pub fn file(f:&File)->Self {
        let mut d=Self::new();
        d.open(255,"",Span::point(1,1));
        if let Some(r)=&f.routes {d.leaf(1,&r.slot,r.span)}
        if let Some(r)=&f.theme {d.leaf(2,"",r.span)}
        if let Some(r)=f.app_decl() {d.leaf(3,&r.root,r.span)}
        for c in &f.components {d.leaf(4,&c.name,c.span)}
        d.close();
        d
    }
}
