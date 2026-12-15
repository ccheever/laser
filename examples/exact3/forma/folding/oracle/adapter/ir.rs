use crate::{check::DialValue,packet,k,text,Folding};
pub(crate) fn dial_text(value:&DialValue)->String{
    let (tag,s)=packet::dial(value);
    text(|dst|k::forma_dial_text(tag,&s,dst).unwrap())
}
pub(crate) fn write(f:&Folding)->String{
    let s=packet::ir(f);
    let mut work=vec![0;128];
    text(|dst|{
        let n=k::forma_folding_ir(&s,&mut work,dst).unwrap();
        if n==u32::MAX{work.resize(work.len()*2,0)}
        n
    })
}
