    let all=[&[0u8;4][..],&theirs.3,&ours.3].concat();
    let (symbols,names)=refs::index(&all);
    let first=contexts.first().map_or("",|c|c.0.as_str());
    let in_base=|name:&str|refs::token(&ours,first,name,true).is_some();
    let value=|book:&refs::ByContext,c:&str,n:&str|refs::token(book,c,n,true).map(|mut t|t["$value"].take());
