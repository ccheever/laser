    let expected=oracle();
    if let Ok(file)=std::env::var("VP_TRACE") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
        let mut line=serde_json::to_vec(&(op,flags,id,s,x,m,&expected)).unwrap();
        line.push(10);
        f.write_all(&line).unwrap();
    }
    if answer!=expected {
        let a=answer.as_ref().unwrap_or_else(|e|e);
        let b=expected.as_ref().unwrap_or_else(|e|e);
        let pos=a.bytes().zip(b.bytes()).take_while(|(x,y)|x==y).count();
        panic!("op {op} flags {flags} id {id} first difference at {pos}: K {:?} vs Rust {:?}",
            String::from_utf8_lossy(&a.as_bytes()[pos.saturating_sub(40)..a.len().min(pos+90)]),
            String::from_utf8_lossy(&b.as_bytes()[pos.saturating_sub(40)..b.len().min(pos+90)]));
    }
