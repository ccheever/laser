    let (bytes, ends)=crate::script::dt_lines(&text);
    let mut ids=vec![0;text.len()];
    let mut n=0;
    if !crate::dt_ffi::dt_lean_split(&bytes,&ends,cases.len() as u64,&mut ids,&mut n).unwrap() {
        return Err(format!("{tag}: expected {} cases, got {n}",cases.len()));
    }
    let mut results=vec![Vec::new();n as usize];
    for (line,id) in text.into_iter().zip(ids) {
        if id!=0 {results[id as usize-1].push(line);}
    }
    Ok(results)
