// This buffer only converts paths and their section tags to the ABI.
// The keys and the binding table are written by K.
fn bindings<'a>(paths: impl Iterator<Item=(u32,&'a Path)>)->Vec<gdr::GdrBinding>{
    let mut text=Vec::new();
    let paths:Vec<_>=paths.map(|(section,ty)|{
        let name=quote!(#ty).to_string();
        let start=u32::try_from(text.len()).unwrap();
        text.extend_from_slice(name.as_bytes());
        gdr::GdrPath{start,size:u32::try_from(name.len()).unwrap(),section}
    }).collect();
    let mut out=vec![gdr::GdrBinding::default();paths.len()];
    assert_eq!(gdr::gdr_bind(&paths,&text,&mut out).unwrap(),0);
    out
}
