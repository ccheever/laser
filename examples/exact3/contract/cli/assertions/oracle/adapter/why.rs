fn component_blast_radius(c:&Component,target:&str,injectors_of:&BTreeMap<String,Vec<String>>)->Vec<String> {
    let edges=reader_edges(c,target,injectors_of);
    let mut seen=vec![0;edges.len()];
    let mut key=vec![0;edges.len()+c.name.len()+16];
    let mut dst=vec![0;256];
    loop {
        let n=cli_k::cli_why_blast(c.name.as_bytes(),target.as_bytes(),&edges,&mut seen,&mut key,&mut dst).unwrap();
        if n == -1 {
            dst.resize(crate::vnext::grow_loan(dst.len(),0),0);
            continue;
        }
        let text=std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap();
        return text.split_terminator('\0').map(str::to_owned).collect();
    }
}
