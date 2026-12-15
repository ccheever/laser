"""Log the declarations actually reached in the Rust reference."""
def instrument(src):
    p=src/"persist.rs"
    s=p.read_text()
    s=s.replace("let root = &file.components",'''let data=crate::harvest::input::settings(file,types,expanded);
    let mut sites=Vec::<u32>::new();
    let root = &file.components''')
    s=s.replace("for p in &child.persist {","for p in &child.persist {sites.push(sites.len()as u32);")
    trace='crate::harvest::record("persist",&data.p,&data.a,"","","",0,&sites.iter().flat_map(|n|n.to_le_bytes()).collect::<Vec<_>>());'
    s=s.replace("let Some(ct) = types.components.first() else {","let Some(ct) = types.components.first() else {"+trace)
    s=s.replace("for p in &expanded.root.persist {","let count=sites.len()as u32;for(i,p)in expanded.root.persist.iter().enumerate(){")
    s=s.replace("if let Some(message) = refusal", "sites.extend([count+i as u32,slot.unwrap()as u32]);if let Some(message) = refusal")
    s=s.replace("\n}\n\n#[cfg(test)]","\n"+trace+"\n}\n\npub(crate) fn test_refusal(name:&str,t:&Ty)->Option<String>{refusal(name,t)}\n#[cfg(test)]")
    p.write_text(s)
