// A large spelling pool can exceed the ABI before any one spelling does.
// Give identical names the first occurrence's ordinal. Compare complete
// byte strings in K, never use a hash as identity.
fn bindings<'a>(paths: impl Iterator<Item=(u32,&'a Path)>)->Vec<gdr::GdrBinding>{
    use crate::pieces::LIMIT;
    let names:Vec<_>=paths.map(|(section,ty)|(section,quote!(#ty).to_string())).collect();
    let mut paths=Vec::with_capacity(names.len());
    let mut out=vec![gdr::GdrBinding::default();names.len()];
    if names.iter().map(|(_,s)|s.len()).sum::<usize>()<=LIMIT {
        let mut text=Vec::new();
        for (section,name) in names {
            paths.push(gdr::GdrPath{start:text.len() as u32,size:name.len() as u32,section});
            text.extend_from_slice(name.as_bytes());
        }
        assert_eq!(gdr::gdr_bind(&paths,&text,&mut out).unwrap(),0);
    } else {
        for (i,(section,name)) in names.iter().enumerate() {
            let key=names[..i].iter().position(|(_,prev)| {
                prev.len()==name.len() && prev.as_bytes().chunks(LIMIT)
                    .zip(name.as_bytes().chunks(LIMIT)).all(|(a,b)|gdr::gdr_path(a,b).unwrap())
            }).unwrap_or(i);
            paths.push(gdr::GdrPath{start:u32::try_from(key).unwrap(),size:0,section:*section});
        }
        assert_eq!(gdr::gdr_bind_keys(&paths,&mut out).unwrap(),0);
    }
    out
}
