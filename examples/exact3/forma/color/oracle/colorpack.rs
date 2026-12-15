fn cword(d:&mut Vec<u8>,n:u32){d.extend(n.to_le_bytes())}
fn ctext(d:&mut Vec<u8>,s:&str){cword(d,s.len() as u32);d.extend(s.as_bytes())}
fn cpixel(d:&mut Vec<u8>,c:exact_color::Rgba8){
    cword(d,u32::from_be_bytes([0,c.r,c.g,c.b]));d.extend(c.a.to_le_bytes())
}
fn cwide(d:&mut Vec<u8>,w:exact_color::Wide){
    cword(d,w.space as u32);
    cword(d,w.missing.iter().enumerate().fold(0,|n,(i,b)|n|((*b as u32)<<i)));
    for x in w.c.into_iter().chain([w.alpha]){d.extend(x.to_le_bytes())}
}
fn chalf(d:&mut Vec<u8>,h:crate::fold::Half){
    use crate::fold::Half::*;
    match h{
        Legacy(c,w)=>{cword(d,1);cpixel(d,c);cwide(d,w)}
        Wide(w)=>{cword(d,2);d.extend([0;12]);cwide(d,w)}
    }
}
fn cfold(f:&crate::fold::Folded)->Vec<u8>{
    use crate::fold::{Folded as F,Host as H};
    let mut d=vec![];
    match f {
        F::One(h)=>{cword(&mut d,1);chalf(&mut d,*h)}
        F::Pair(l,r)=>{cword(&mut d,2);chalf(&mut d,*l);chalf(&mut d,*r)}
        F::Host(H::Role(s))=>{cword(&mut d,3);ctext(&mut d,s)}
        F::Host(H::Platform(s,p))=>{cword(&mut d,4);ctext(&mut d,s);ctext(&mut d,&p[0]);ctext(&mut d,&p[1])}
    }
    d
}
fn cname(v:&crate::fold::Named)->(u32,Vec<u8>){
    use crate::fold::Named::*;
    match v{
        Unknown=>(0,vec![]),Color(f)=>(1,cfold(f)),Number(n)=>(2,n.to_le_bytes().to_vec()),
        Length(_)=>(3,vec![]),Duration(_)|Easing(_)=>(4,vec![]),Shadow(_)=>(5,vec![]),
        Type(_)=>(6,vec![]),Family(_)=>(7,vec![]),Role(s)=>(8,s.as_bytes().to_vec())
    }
}
