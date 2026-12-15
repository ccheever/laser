// The same typed envelope is used for callback answers and Rust examples.
fn face_text(out:&mut Vec<u8>,s:Option<&str>){
    out.extend(s.map_or(u32::MAX,|v|v.len() as u32).to_le_bytes());
    if let Some(v)=s{out.extend(v.as_bytes())}
}
fn face_length(l:&Length)->(u32,Vec<u8>){
    match l{
        Length::Px(n)=>(2,n.to_le_bytes().to_vec()),Length::Rem(n)=>(3,n.to_le_bytes().to_vec()),
        Length::Em(n)=>(4,n.to_le_bytes().to_vec()),Length::Named(n)=>(5,n.as_bytes().to_vec()),
        Length::Base(r)=>(6,r.css().into_bytes())
    }
}
fn face_type(t:&Type)->Vec<u8>{
    let mut out=vec![];
    face_text(&mut out,t.style.as_deref());
    out.extend(t.weight.map_or(65536,u32::from).to_le_bytes());
    let (tag,body)=face_length(&t.size);
    out.extend(tag.to_le_bytes());
    if tag>=5 {out.extend((body.len() as u32).to_le_bytes())}
    out.extend(body);
    face_text(&mut out,t.leading.as_deref());
    out.extend(u32::from(t.family.is_some()).to_le_bytes());
    if let Some(s)=&t.family{out.extend(s.as_bytes())}
    out
}
fn face_answer(n:&crate::fold::Named)->(u32,Vec<u8>){
    use crate::fold::Named as N;
    match n {
        N::Unknown=>(0,vec![]),N::Number(n)=>(1,n.to_le_bytes().to_vec()),
        N::Length(l)=>face_length(l),N::Family(f)=>(7,f.as_bytes().to_vec()),N::Type(t)=>(8,face_type(t)),_=>(9,vec![])
    }
}
fn face_reply(out:&mut Vec<u8>,(tag,data):(u32,Vec<u8>)){
    out.extend(tag.to_le_bytes());out.extend((data.len() as u32).to_le_bytes());out.extend(data)
}
