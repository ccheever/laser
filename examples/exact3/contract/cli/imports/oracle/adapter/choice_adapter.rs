    let mut kinds=Vec::new();
    let mut ends=Vec::new();
    let mut names=Vec::new();
    for (kind,name) in from.names.keys(){
        kinds.push(match kind{
            Kind::Component=>0,Kind::Call=>1,Kind::Style=>2,Kind::Decoration=>3,
            Kind::Atom=>4,Kind::Keyframes=>5,Kind::Timeline=>6,
        });
        names.extend_from_slice(name.as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let len=kinds.len();
    let mut dst=vec![0;256+u.path.len()+n.name.len()+names.len()+4*len];
    let size=cli_k::choices::cli_import_unknown(u.path.as_bytes(),n.name.as_bytes(),&names,&kinds,&ends,
        &mut vec![0;len],&mut vec![0;len],&mut vec![0;len],&mut dst).unwrap();
    dst.truncate(usize::try_from(size).unwrap());
    name_error("contract-use-unknown",String::from_utf8(dst).unwrap(),n.span)
