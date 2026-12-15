
use crate::{Checked,Length,Value,Folding,Folded,check::DialValue};
fn paint(f:&Folded)->Vec<u8>{crate::fold::pack_check(f)}
pub(crate) fn dial(d:&DialValue)->(u32,Vec<u8>){
    match d{
        DialValue::Inherited(_)=>(0,vec![]),
        DialValue::Color(f)=>(1,paint(f)),
        DialValue::Number(n)=>(2,n.to_le_bytes().to_vec()),
        DialValue::Length(n)=>(3,n.to_le_bytes().to_vec()),
    }
}
impl Tape {
    fn optional(&mut self,i:usize,v:Option<&str>){if let Some(text)=v{self.text(i,text)}}
    fn pairs(&mut self,i:usize,v:&[(&str,&str)]){
        self.list(i,v,|s,p,(l,r)|{
            let a=s.obj(p,2);s.text(a,l);s.text(a+4,r)
        })
    }
    fn value(&mut self,p:usize,v:&Value,css:bool){
        let a=self.obj(p,4);
        if css {self.text(a,&v.css())}
        let tag=match v{
            Value::Inherited(_)=>0,
            Value::Color(f)=>{self.link(a+4);self.0.extend(paint(f));1},
            Value::Length(_)=>2,Value::Number(_)=>3,Value::Shadow(_)=>4,
            Value::Duration(_)=>5,Value::Easing(_)=>6,
            Value::Type(t)=>{
                self.word(a+12,match t.size{
                    Length::Px(_)=>0,Length::Rem(_)=>1,Length::Em(_)=>2,Length::Named(_)=>3,Length::Base(_)=>4,
                });7
            }
            Value::Family(_)=>8
        };
        self.word(a+8,tag)
    }
    fn checked(&mut self,ts:&[Checked],css:bool){
        self.list(52,ts,|s,p,t|{
            let a=s.obj(p,7);
            s.text(a,&t.name);s.word(a+4,t.kind as u32);s.optional(a+8,t.role.as_deref());
            s.word(a+12,t.fixed as u32);
            s.list(a+16,&t.values,|s,p,v|s.value(p,v,css));
            s.strings(a+20,&t.dials);s.strings(a+24,&t.pairs)
        })
    }
}
pub(crate) fn names(styles:&[(&str,&str)],lengths:&[&str])->Vec<u8>{
    let mut s=Tape(vec![0;8]);s.pairs(0,styles);s.list(4,lengths,|s,p,v|s.text(p,v));s.0
}
pub(crate) fn modes(d:&Design,modes:&[(&str,&str)])->Vec<u8>{
    let mut s=Tape(vec![0;72]);
    s.list(4,&d.axes,|s,p,x|{let a=s.obj(p,5);s.at(a,&x.name);s.strings(a+16,&x.values)});
    s.pairs(68,modes);s.0
}
pub(crate) fn lookup(ts:&[Checked])->Vec<u8>{
    let mut s=Tape(vec![0;72]);
    s.list(52,ts,|s,p,t|{
        let a=s.obj(p,5);s.text(a,&t.name);
        let n=s.obj(a+16,1);s.word(n,t.values.len() as u32)
    });s.0
}
pub(crate) fn white(ts:&[Checked])->Vec<u8>{
    let mut s=Tape(vec![0;72]);s.checked(ts,false);s.0
}
pub(crate) fn checked(d:&Design,v:&Vocab,ts:&[Checked],tuples:usize)->Vec<u8>{
    let mut s=Tape(design(d,v));s.word(48,tuples.try_into().unwrap());s.checked(ts,true);s.0
}
pub(crate) fn ir(f:&Folding)->Vec<u8>{
    let mut s=Tape(checked(&f.design,&Vocab::default(),&f.tokens,f.tuples));
    s.strings(56,&f.dials);
    s.list(60,&f.fallbacks,|s,p,pair|if let Some(pair)=pair{s.strings(p,pair)});
    s.list(64,&f.icons,|s,p,x|{
        let a=s.obj(p,4);s.text(a,&x.name);s.optional(a+4,x.sf.as_deref());
        s.optional(a+8,x.material.as_deref());s.optional(a+12,x.svg.as_deref())
    });
    s.0
}
pub(crate) fn errors(es:&[crate::Diagnostic])->Vec<u8>{
    let mut b=vec![];
    for e in es{
        b.extend(e.line.to_le_bytes());b.extend(e.col.to_le_bytes());
        for text in [e.id,&e.message]{b.extend((text.len() as u32).to_le_bytes());b.extend(text.as_bytes())}
    }
    b
}
