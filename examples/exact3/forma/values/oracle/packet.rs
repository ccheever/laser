// Reversible projection of the public Rust shape to the K input. Each
// name is indexed by its physical offset for borrowed results and callbacks.
#[derive(Default)]
struct Packet<'a>{
    bytes:Vec<u8>,
    names:Vec<(u32,&'a str)>,
}
impl<'a> Packet<'a>{
    fn head(&mut self,tag:u32,x:f64)->usize{
        let p=self.bytes.len();
        self.bytes.extend(0u32.to_le_bytes());
        self.bytes.extend(tag.to_le_bytes());
        self.bytes.extend(x.to_le_bytes());p
    }
    fn close(&mut self,p:usize){
        let size=(self.bytes.len()-p) as u32;
        self.bytes[p..p+4].copy_from_slice(&size.to_le_bytes());
    }
    fn record(&mut self,r:&'a Residual){
        let p=self.head(0,r.px);
        for (atom,c) in &r.terms {
            let q=self.head(match atom{Atom::Base(_)=>1,Atom::Min(_)=>2,Atom::Max(_)=>3,Atom::Clamp(_)=>4},*c);
            match atom{
                Atom::Base(s)=>{self.names.push((q as u32,s));self.bytes.extend(s.as_bytes())}
                Atom::Min(v)|Atom::Max(v)=>for a in v{self.record(a)},
                Atom::Clamp(v)=>for a in v.iter(){self.record(a)},
            }
            self.close(q);
        }
        self.close(p);
    }
    fn pack(args:impl IntoIterator<Item=&'a Residual>)->Self{
        let mut p=Packet::default();
        for a in args{p.record(a)}
        p
    }
    fn name(&self,offset:u32)->&'a str{
        self.names.iter().find(|(at,_)| *at==offset).unwrap().1
    }
}
