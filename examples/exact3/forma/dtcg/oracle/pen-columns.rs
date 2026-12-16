pub(crate) fn pen_columns(r:Read)->Vec<u8>{
    use crate::samples::{definition,field,u};
    let mut b=vec![];u(&mut b,0);
    u(&mut b,r.defs.len() as u32);
    for d in &r.defs {definition(&mut b,d);}
    u(&mut b,r.layers.len() as u32);
    for l in r.layers {
        u(&mut b,l.scopes.len() as u32);
        for s in l.scopes {
            match s {
                Scope::Base=>u(&mut b,0),
                Scope::Scheme(dark)=>{u(&mut b,1);u(&mut b,dark as u32);}
                Scope::Axis(a,v)=>{u(&mut b,2);field(&mut b,&a);field(&mut b,&v);}
                Scope::All(all)=>{
                    u(&mut b,3);u(&mut b,all.len() as u32);
                    for x in all{match x{
                        Scope::Scheme(dark)=>{u(&mut b,1);u(&mut b,dark as u32);}
                        Scope::Axis(a,v)=>{u(&mut b,2);field(&mut b,&a);field(&mut b,&v);}
                        _=>panic!("non-elementary scope")
                    }}
                }
            }
        }
        u(&mut b,l.defs.len() as u32);
        for i in l.defs {u(&mut b,i as u32);}
    }
    u(&mut b,r.unused.len() as u32);
    for (i,why) in r.unused {u(&mut b,i as u32);field(&mut b,&why);}
    u(&mut b,r.written.len() as u32);
    for ((a,v),names) in r.written {
        field(&mut b,&a);
        u(&mut b,v.is_some() as u32);
        if let Some(s)=v {field(&mut b,&s);}
        u(&mut b,names.len() as u32);
        for s in names {field(&mut b,&s);}
    }
    u(&mut b,r.dims.len() as u32);
    for (a,vs) in r.dims {
        field(&mut b,&a);
        u(&mut b,vs.len() as u32);
        for v in vs {field(&mut b,&v);}
    }
    u(&mut b,r.flat as u32);
    b
}
