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
