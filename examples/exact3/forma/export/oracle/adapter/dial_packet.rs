pub(crate) fn offers(f:&crate::Folding,rows:&[(String,bool,Option<String>)])->Vec<u8>{
    let mut s=Tape(vec![0;8]);
    s.list(0,&f.design.dials,|s,p,x|{
        let a=s.obj(p,2);s.text(a,&x.name.value);s.word(a+4,x.kind as u32)
    });
    s.list(4,rows,|s,p,(line,moved,want)|{
        let a=s.obj(p,3);s.text(a,line);s.word(a+4,*moved as u32);
        if let Some(v)=want{s.text(a+8,v)}
    });
    s.0
}
pub(crate) fn groups(f:&crate::Folding,rows:&[(&str,&str,&str)])->Vec<u8>{
    let mut s=Tape(vec![0;8]);
    s.list(0,&f.design.dials,|s,p,x|{
        let a=s.obj(p,2);s.text(a,&x.name.value);s.text(a+4,&x.value.value)
    });
    s.list(4,rows,|s,p,(dial,token,value)|{
        let a=s.obj(p,3);s.text(a,dial);s.text(a+4,token);s.text(a+8,value)
    });
    s.0
}
pub(crate) fn marks(f:&crate::Folding,ops:&[crate::Op],under:&[&str],modes:&[Vec<(String,String)>])->Vec<u8>{
    let mut s=Tape(vec![0;16]);
    s.list(0,ops,|s,p,op|{
        let a=s.obj(p,4);
        match op{
            crate::Op::SetToken{name,when,value,..}=>{
                s.word(a,2);s.text(a+4,name);s.list(a+8,when,Tape::pair);s.text(a+12,value)
            }
            crate::Op::SetDial{..}=>s.word(a,1),
            _=>{}
        }
    });
    s.list(4,&f.design.tokens.iter().zip(&f.tokens).collect::<Vec<_>>(),|s,p,(t,c)|{
        let a=s.obj(p,5);s.text(a,&t.name.value);s.token(a+4,t);s.text(a+8,&c.name);
        if let Some(role)=&c.role{s.text(a+12,role)}
        s.list(a+16,&c.dials.iter().chain(&c.names).collect::<Vec<_>>(),|s,p,x|s.text(p,x))
    });
    s.list(8,under,|s,p,x|s.text(p,x));
    s.list(12,modes,|s,p,row|s.list(p,row,Tape::pair));
    s.0
}
