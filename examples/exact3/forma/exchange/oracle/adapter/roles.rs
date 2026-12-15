pub(super) fn split_roles(design:&Design,roles:&[(String,bool)],tokens:&[Mapped],offered:&[Offer])->Vec<Offer>{
    let data=reach::Reach::new(design,roles,tokens,offered,None).split();
    let mut v=View(&data);let mut out=vec![];
    while !v.0.is_empty(){
        let t=&design.tokens[v.word() as usize];
        out.push(Offer{role:t.name.value.clone(),token:t.value.value.clone(),ops:vec![],note:Some(v.text())})
    }
    out
}
pub(super) fn orphaned_dial<'a>(design:&'a Design,t:&crate::Token)->Option<&'a str>{
    let (s,i)=crate::xwire::orphan(design,t);
    let mut tab=vec![0;7*design.dials.len()+3];
    let id=k::forma_import_orphan(&s,i,&mut tab).unwrap();
    id.checked_sub(1).map(|j|design.dials[j as usize].name.value.as_str())
}
