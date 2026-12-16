fn dt_encode(scripts:&[Scripted],prepared:&[crate::Prepared],observations:&[Vec<String>],digest:&str)->Result<String,String>{
    let mut text=Vec::<u8>::new();
    let mut ends=vec![];
    let mut counts=vec![];
    let mut longest=0;
    let mut push=|s:&str|->Result<(),String>{
        longest=longest.max(s.len());
        text.extend_from_slice(s.as_bytes());
        ends.push(u32::try_from(text.len()).map_err(|_|"gate input too large")?);
        Ok(())
    };
    for ((s,p),lines) in scripts.iter().zip(prepared).zip(observations){
        push(&s.case.name)?;
        push(&hash(leanrun::module(&[crate::clone_case(&p.lean)]).as_bytes()))?;
        counts.push(u32::try_from(lines.len()).map_err(|_|"too many lines")?);
        for line in lines {push(line)?;}
    }
    push(digest)?;
    for file in programs() {push(&file)?;}
    let max=u32::MAX as usize;
    let mut quoted=vec![0;longest.saturating_mul(6).saturating_add(2).min(max)];
    let mut bytes=vec![0;text.len().saturating_add(64).min(max)];
    loop {
        let n=crate::dt_ffi::dt_record(&text,&ends,&counts,&mut quoted,&mut bytes).unwrap();
        match n {
            -1 if bytes.len()<max=>bytes.resize(bytes.len().saturating_mul(2).min(max),0),
            n if n<0=>return Err(format!("gate record encoding failed ({n})")),
            n=>{bytes.truncate(n as usize);return String::from_utf8(bytes).map_err(|e|e.to_string());}
        }
    }
}
