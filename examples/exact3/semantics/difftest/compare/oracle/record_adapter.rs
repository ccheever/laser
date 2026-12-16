fn dt_encode(scripts:&[Scripted],prepared:&[crate::Prepared],observations:&[Vec<String>],digest:&str)->Result<String,String>{
    let mut text=Vec::new();
    dt_encode_into(scripts,prepared,observations,digest,&programs(),&mut text)?;
    String::from_utf8(text).map_err(|e|e.to_string())
}

fn dt_encode_into(scripts:&[Scripted],prepared:&[crate::Prepared],observations:&[Vec<String>],
                  digest:&str,files:&[String],text:&mut Vec<u8>)->Result<(),String>{
    // One escaped fragment plus the largest pair of surrounding tokens.
    const PART:usize=1024;
    let mut quoted=[0;6*PART+2];
    let mut bytes=[0;6*PART+64];
    let mut job=[0u64;5];
    loop {
        let row=job[1] as usize;
        let item=job[2] as usize;
        let replay;
        let mut lines=0;
        let mut field:&str=match job[0] {
            0=>"",
            1=>{lines=observations[row].len() as u64;""}
            2=>&observations[row][item],
            3=>&scripts[row].case.name,
            4=>{
                replay=hash(leanrun::module(&[crate::clone_case(&prepared[row].lean)]).as_bytes());
                &replay
            }
            5=>digest,
            6=>&files[item],
            7=>return Ok(()),
            _=>unreachable!(),
        };
        loop {
            let mut end=field.len().min(PART);
            while !field.is_char_boundary(end){end-=1;}
            let (part,rest)=field.split_at(end);
            let n=crate::dt_ffi::dt_record_next(scripts.len() as u64,prepared.len() as u64,
                observations.len() as u64,files.len() as u64,lines,part.as_bytes(),!rest.is_empty(),
                &mut job,&mut quoted,&mut bytes).unwrap();
            if n<0{return Err(format!("gate record encoding failed ({n})"))}
            text.extend_from_slice(&bytes[..n as usize]);
            if rest.is_empty(){break}
            field=rest;
        }
    }
}
