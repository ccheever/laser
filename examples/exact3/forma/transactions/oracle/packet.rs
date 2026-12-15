use crate::{Folding,Retention,Value,Folded,Host,Length,Half,fold};
fn put(b:&mut Vec<u8>,v:u32){b.extend(v.to_le_bytes())}
fn text(b:&mut Vec<u8>,s:&str){put(b,s.len() as u32);b.extend(s.as_bytes())}
impl Tape{
    fn bytes(&mut self,i:usize,b:&[u8]){
        let a=self.obj(i,1);self.word(a,b.len().try_into().unwrap());self.0.extend(b)
    }
    fn opt(&mut self,i:usize,v:&Option<String>){if let Some(x)=v{self.text(i,x)}}
    fn set(&mut self,i:usize,v:&std::collections::BTreeSet<String>){
        self.list(i,&v.iter().collect::<Vec<_>>(),|s,p,w|s.text(p,w))
    }
    fn retention(&mut self,r:Option<&Retention>){
        if let Some(r)=r{
            self.set(48,&r.native_params);
            self.set(52,&r.words);
            self.set(56,&r.folded);
            self.word(60,r.bindable as u32|((r.computed as u32)<<1)|((r.computed_measure as u32)<<2))
        }else{self.word(60,8)}
    }
    fn exprs(&mut self,x:&[(String,bool)]){
        self.list(72,x,|s,p,(expr,strict)|{
            let a=s.obj(p,2);s.text(a,expr);s.word(a+4,*strict as u32)
        })
    }
    fn value(&mut self,p:usize,v:&Value){
        let a=self.obj(p,7);self.text(a,&v.css());
        let repr=Parts::loan(&Some(v.clone()));
        self.word(a+4,u32::from_le_bytes(repr.shape[..4].try_into().unwrap()));
        self.bytes(a+20,&repr.shape);self.bytes(a+24,&repr.numbers);
        match v{
            Value::Color(Folded::Host(Host::Role(w)))=>self.text(a+8,w),
            Value::Type(t)=>{
                self.list(a+12,&t.longhands(),|s,p,w|s.text(p,w));self.opt(a+16,&t.family)
            }
            Value::Family(f)=>self.text(a+16,f),
            _=>()
        }
    }
}
pub(crate) fn retention(d:&Design,r:&Retention)->Vec<u8>{
    let mut s=Tape(vec![0;80]);append(&mut s,0,d,&Vocab::default());s.retention(Some(r));s.0
}
pub(crate) fn synthetic(exprs:&[(String,bool)],lines:&[u32])->Vec<u8>{
    let mut s=Tape(vec![0;80]);s.exprs(exprs);
    s.list(76,lines,|s,p,x|s.word(p,*x));s.0
}
pub(crate) fn session(f:Option<&Folding>,r:Option<&Retention>,v:&Vocab,x:&[(String,bool)])->Vec<u8>{
    let mut s=Tape(vec![0;80]);s.exprs(x);s.retention(r);
    if let Some(f)=f{
        append(&mut s,0,&f.design,v);
        s.list(64,&f.tokens,|s,p,t|{
            let a=s.obj(p,5);s.text(a,&t.name);s.word(a+4,t.kind as u32);
            s.opt(a+8,&t.role);s.word(a+12,t.fixed as u32);
            s.list(a+16,&t.values,Tape::value)
        });
        s.list(68,&f.icons,|s,p,x|{
            let a=s.obj(p,4);s.text(a,&x.name);s.opt(a+4,&x.sf);s.opt(a+8,&x.material);s.opt(a+12,&x.svg)
        })
    }
    s.0
}
pub(crate) fn paths(files:&[(String,String)],ops:&[(String,crate::Op)],app:&str)->Vec<u8>{
    let mut s=Tape(vec![0;12]);s.text(0,app);
    s.list(4,files,|s,p,x|s.text(p,&x.0));s.list(8,ops,|s,p,x|s.text(p,&x.0));s.0
}
