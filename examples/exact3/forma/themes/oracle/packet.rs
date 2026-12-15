pub(crate) type Side=(u32,String,String,Option<String>,Option<String>,Option<String>,String,String);
pub(crate) type Answer=(Option<String>,Option<String>,bool);

pub(crate) fn sides(sides:&[Side],responses:&[Answer])->Vec<u8>{
    let mut s=Tape(vec![0;16]);
    s.list(0,&sides.iter().zip(responses).collect::<Vec<_>>(),|s,p,((mode,var,shown,l,r,other,kind,token),(a,b,error))|{
        let row=s.obj(p,11);
        s.text(row,token);s.text(row+4,var);s.text(row+8,shown);
        s.word(row+12,*mode);s.text(row+16,kind);
        for (j,x) in [l,r,other,a,b].into_iter().enumerate(){
            if let Some(v)=x{s.text(row+20+j*4,v)}
        }
        s.word(row+40,*error as u32)
    });
    s.0
}

pub(crate) fn replies(data:Vec<u8>,why:&[Option<String>])->Vec<u8>{
    let mut s=Tape(data);
    s.list(4,why,|s,p,q|if let Some(v)=q{s.text(p,v)});
    s.0
}

use crate::import::engine::{self,Names,Fate,Decl};
pub(crate) fn fates(decls:&[Decl],names:&Names,results:&[Fate],why:&[Option<String>])->Vec<u8>{
    let mut s=Tape(crate::xwire::declarations(decls,Some(names),&[],&[]));
    s.list(12,&decls.iter().enumerate().collect::<Vec<_>>(),|s,p,(i,(label,_,_,_))|{
        let row=s.obj(p,4);
        s.text(row,label);
        let tag=match &results[*i]{
            Fate::Mapped=>0,
            Fate::Collided(var)=>{s.text(row+8,&names.names[var]);1},
            Fate::Superseded=>2,Fate::NotColour=>3,Fate::Aux=>4,Fate::Deep=>5,
            Fate::Unresolved(t)=>{s.text(row+8,&engine::block_name(t));6}
        };
        s.word(row+4,tag);
        if let Some(v)=&why[*i]{s.text(row+12,v)}
    });
    s.0
}

pub(crate) type Draft=(Vec<usize>,String,Vec<(String,String)>,Option<String>);
pub(crate) type Extra=(String,String);
pub(crate) fn drafts(decls:&[Decl],names:&Names,rows:&[Draft])->Vec<u8>{
    let mut s=Tape(crate::xwire::declarations(decls,Some(names),&[],&[]));
    s.list(12,decls,|s,p,(label,_,_,_)|{
        let m=s.obj(p,1);s.text(m,label)
    });
    s.list(4,rows,|s,p,(own,k,values,why)|{
        let m=s.obj(p,4);
        s.list(m,own,|s,p,i|s.word(p,*i as u32));
        s.text(m+4,k);s.list(m+8,values,Tape::pair);
        if let Some(msg)=why{s.text(m+12,msg)}
    });
    s.0
}
pub(crate) fn radius(tokens:&[crate::import::Mapped],vars:&[String])->Vec<u8>{
    let mut s=Tape(vec![0;4]);
    s.list(0,&tokens.iter().enumerate().collect::<Vec<_>>(),|s,p,(i,t)|{
        let m=s.obj(p,2);s.text(m,&t.name);
        if let Some(j)=i.checked_sub(tokens.len()-vars.len()){s.text(m+4,&vars[j])}
    });
    s.0
}
pub(crate) fn review(data:Vec<u8>,tokens:&[crate::import::Mapped],start:usize,made:&[usize],extra:&[Extra],why:&[Option<String>])->Vec<u8>{
    let mut s=Tape(data);
    s.list(8,&tokens.iter().enumerate().collect::<Vec<_>>(),|s,p,(i,t)|{
        let m=s.obj(p,5);s.text(m,&t.name);
        if let Some(msg)=&why[*i]{s.text(m+4,msg)}
        if let Some(j)=i.checked_sub(start){
            if j<made.len(){s.word(m+8,made[j] as u32+1)}
            else{let (var,written)=&extra[j-made.len()];s.text(m+12,var);s.text(m+16,written)}
        }
    });
    s.0
}

pub(crate) type Entry=(usize,String,String,String,u32,String,String);
pub(crate) fn sheet(entries:&[Entry],first:usize)->Vec<u8>{
    let mut s=Tape(vec![0;8]);
    s.word(4,first as u32);
    s.list(0,entries,|s,p,(seq,block,name,value,bits,class,mapped)|{
        let row=s.obj(p,7);
        s.text(row,name);s.text(row+4,value);s.text(row+8,block);
        s.word(row+12,*bits);s.word(row+16,*seq as u32);
        s.text(row+20,class);s.text(row+24,mapped)
    });
    s.0
}
