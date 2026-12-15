fn why_selected(mode:u32, owner:&str, name:&str, query:&str)->bool {
    match cli_k::cli_why_select(mode,owner.as_bytes(),name.as_bytes(),query.as_bytes()).unwrap() {
        0=>false, 1=>true, _=>unreachable!("UTF-8 syntax names")
    }
}

fn collect_ident_refs(expr:&Expr)->Vec<String> {
    let events=reference_events(expr);
    let mut order=vec![0;events.len()/5];
    let mut bytes=vec![0;events.len()];
    let n=cli_k::cli_why_refs(&events,&mut order,&mut bytes).unwrap();
    let mut names=Vec::new();
    let mut rest=&bytes[..usize::try_from(n).unwrap()];
    while !rest.is_empty() {
        let size=u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        names.push(std::str::from_utf8(&rest[4..4+size]).unwrap().to_owned());
        rest=&rest[4+size..];
    }
    names
}
