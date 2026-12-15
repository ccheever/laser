// Pointers are u32 byte offsets from this packet. Every list stores
// its length followed by offsets. Zero distinguishes absence from [].
use crate::{At,Design,Token,Vocab};
struct Tape(Vec<u8>);
impl Tape {
    fn here(&self)->usize {self.0.len()}
    fn reserve(&mut self,n:usize)->usize {
        let i=self.here();self.0.resize(i+4*n,0);i
    }
    fn word(&mut self,i:usize,v:u32){self.0[i..i+4].copy_from_slice(&v.to_le_bytes())}
    fn link(&mut self,i:usize){self.word(i,self.here().try_into().unwrap())}
    fn obj(&mut self,i:usize,n:usize)->usize{self.link(i);self.reserve(n)}
    fn text(&mut self,i:usize,v:&str){
        let at=self.obj(i,1);
        self.word(at,v.len().try_into().unwrap());
        self.0.extend(v.as_bytes())
    }
    fn at(&mut self,i:usize,v:&At<String>){
        self.text(i,&v.value);self.word(i+4,v.line);self.word(i+8,v.col)
    }
    fn list<T>(&mut self,i:usize,v:&[T],f:impl Fn(&mut Self,usize,&T)){
        let at=self.obj(i,1+v.len());
        self.word(at,v.len().try_into().unwrap());
        for (j,item) in v.iter().enumerate(){f(self,at+4+j*4,item)}
    }
    fn strings(&mut self,i:usize,v:&[String]){self.list(i,v,|s,p,w|s.text(p,w))}
    fn pair(&mut self,i:usize,v:&(String,String)){
        let at=self.obj(i,2);self.text(at,&v.0);self.text(at+4,&v.1)
    }
    fn token(&mut self,i:usize,t:&Token){
        let a=self.obj(i,9);
        self.at(a,&t.name);self.at(a+12,&t.value);
        if let Some(k)=&t.kind{self.text(a+24,k)}
        self.list(a+28,&t.whens,|s,p,w|{
            let a=s.obj(p,6);s.at(a,&w.value);s.word(a+12,w.line);s.word(a+16,w.col);
            s.list(a+20,&w.conds,Self::pair)
        });
        self.list(a+32,&t.meta,Self::pair)
    }
}
pub(crate) fn design(d:&Design,v:&Vocab)->Vec<u8>{
    let mut s=Tape(vec![0;48]);s.text(0,&d.name);
    s.list(4,&d.axes,|s,p,x|{
        let a=s.obj(p,5);s.at(a,&x.name);s.word(a+12,x.under_dark as u32);s.strings(a+16,&x.values)
    });
    s.list(8,&d.dials,|s,p,x|{
        let a=s.obj(p,9);s.at(a,&x.name);s.at(a+12,&x.value);s.word(a+24,x.kind as u32);
        if let Some(pair)=&x.range{s.pair(a+28,pair)}
        s.list(a+32,&x.meta,Tape::pair)
    });
    s.list(12,&d.tokens,Tape::token);s.list(16,&d.icons,Tape::token);s.list(20,&d.params,Tape::token);
    s.list(24,&d.components,|s,p,c|{
        let a=s.obj(p,4);s.at(a,&c.name);
        s.list(a+12,&c.params,|s,p,x|{
            let a=s.obj(p,9);s.at(a,&x.name);s.at(a+12,&x.value);s.text(a+24,&x.kind);
            if let Some(pair)=&x.range{s.pair(a+28,pair)}
            s.list(a+32,&x.meta,Tape::pair)
        })
    });
    if let Some(rows)=&d.exports{s.list(28,rows,|s,p,e|{let a=s.obj(p,3);s.at(a,e)})}
    s.list(32,&v.roles,|s,p,r|{
        let a=s.obj(p,5);s.text(a,&r.name);s.word(a+4,r.system as u32);
        s.text(a+8,&r.fallback[0]);s.text(a+12,&r.fallback[1]);s.word(a+16,r.accent as u32)
    });
    s.strings(36,&v.named_lengths);s.list(40,&v.sizes,Tape::pair);s.strings(44,&v.bases);
    s.0
}
