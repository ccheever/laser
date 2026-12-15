use crate::import::{Mapped,Offer};

impl Tape{
    fn mapped(&mut self,p:usize,t:&Mapped){
        let a=self.obj(p,9);self.text(a,&t.name);self.text(a+12,&t.value);
        if let Some(kind)=t.kind{self.text(a+24,kind)}
        self.list(a+28,&t.whens,|s,p,(conds,value)|{
            let w=s.obj(p,6);s.text(w,value);s.list(w+20,conds,Self::pair)
        });
    }
}
pub(crate) fn packet(d:&Design,v:&Vocab,tokens:&[Mapped],axes:&[(String,Vec<String>)],owned:&[&str],offered:&[Offer])->Vec<u8>{
    let mut s=Tape(design(d,v));
    s.list(48,tokens,Tape::mapped);
    s.list(52,axes,|s,p,(name,values)|{
        let a=s.obj(p,5);s.text(a,name);s.strings(a+16,values)
    });
    s.list(56,owned,|s,p,name|s.text(p,name));
    s.list(60,offered,|s,p,o|{
        let a=s.obj(p,2);s.text(a,&o.role);s.word(a+4,o.ops.len() as u32)
    });
    s.0
}

use crate::import::engine::{Decl,Names};

pub(crate) fn declarations(decls:&[Decl],names:Option<&Names>,proposed:&[Option<String>],themes:&[String])->Vec<u8>{
    let mut s=Tape(vec![0;16]);
    s.list(0,&decls.iter().enumerate().collect::<Vec<_>>(),|s,p,(i,(_,var,value,targets))|{
        let a=s.obj(p,6);s.text(a,var);s.text(a+4,value);
        if let Some(m)=names{
            if let Some(t)=m.names.get(var){s.text(a+8,t)}
            if let Some(c)=m.collided.get(var){s.text(a+12,c)}
            s.word(a+20,m.aux.contains(var) as u32);
        }else if let Some(Some(t))=proposed.get(*i){s.text(a+8,t)}
        s.list(a+16,targets,|s,p,(theme,dark)|{
            let t=s.obj(p,2);if let Some(x)=theme{s.text(t,x)}s.word(t+4,*dark as u32)
        });
    });
    if let Some(m)=names{s.strings(4,&m.order)}
    s.strings(8,themes);s.0
}
pub(crate) fn answers(data:Vec<u8>,values:&[Option<String>])->Vec<u8>{
    let mut s=Tape(data);
    s.list(12,values,|s,p,x|if let Some(x)=x{s.text(p,x)});
    s.0
}

pub(crate) fn orphan(d:&Design,t:&Token)->(Vec<u8>,u32){
    let mut s=Tape(design(d,&Vocab::default()));
    let id=d.tokens.iter().position(|x|std::ptr::eq(x,t));
    if id.is_none(){s.token(64,t)}
    (s.0,id.map_or(u32::MAX,|i|i as u32))
}
pub(crate) fn roles(roles:&[(String,bool)])->Vec<u8>{
    let mut out=vec![];
    for (name,system) in roles{
        out.push(*system as u8);out.extend(u32::try_from(name.len()).unwrap().to_le_bytes());out.extend(name.as_bytes())
    }
    out
}

pub(crate) fn validation(data:Vec<u8>,messages:&[Option<String>])->Vec<u8>{
    let mut s=Tape(data);
    s.list(68,messages,|s,p,x|if let Some(message)=x{s.text(p,message)});
    s.0
}
pub(crate) fn reply(reply:&Result<crate::Folding,Vec<crate::Diagnostic>>)->Vec<u8>{
    let mut s=Tape(vec![0;12]);
    match reply{
        Ok(f)=>{
            s.word(8,1);
            s.list(4,&f.tokens,|s,p,t|{
                let a=s.obj(p,2);s.text(a,&t.name);s.text(a+4,t.kind.name())
            })
        }
        Err(ds)=>s.list(0,ds,|s,p,d|{
            let a=s.obj(p,4);
            s.word(a,d.line);s.word(a+4,d.col);s.text(a+8,d.id);s.text(a+12,&d.message)
        })
    }
    s.0
}

pub(crate) fn sources(tokens:&[Mapped],sources:&[(String,Vec<crate::import::Unmapped>)])->Vec<u8>{
    let mut s=Tape(vec![0;96]);
    s.list(48,tokens,Tape::mapped);
    s.list(84,sources,|s,p,(name,from)|{
        let a=s.obj(p,2);s.text(a,name);s.list(a+4,from,|s,p,u|s.text(p,&u.block))
    });
    s.0
}
