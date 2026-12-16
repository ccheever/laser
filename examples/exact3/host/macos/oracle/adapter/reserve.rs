fn reserve(to:&str,names:&mut Vec<u8>)->Result<(),&'static str>{
    use crate::adapter::k;
    let end=k::mac_dest(to.as_bytes()).unwrap();
    if end<0{return Err("choose a path under Resources/")}
    let tail=&to[10..];
    let root=folded(&to[10..end as usize]);
    if k::mac_reserved(root.as_bytes()).unwrap(){
        return Err("choose a name outside the host's reserved bundle resources")
    }
    if !k::mac_dest_components(tail.as_bytes()).unwrap(){
        return Err("use a relative path of unambiguous names separated by /")
    }
    let key=folded(tail);
    let used=u32::try_from(names.len()).unwrap();
    loop {
        let n=k::mac_reserve_tree(key.as_bytes(),tail.as_bytes(),used,names).unwrap();
        if n== -1{return Err("choose distinct, non-overlapping destinations with consistent spelling")}
        assert!(n>=0);
        if n as usize<=names.len(){names.truncate(n as usize);return Ok(())}
        names.resize(n as usize,0);
    }
}
