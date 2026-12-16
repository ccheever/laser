pub fn apply_machine_fixes(report:&CheckReport) -> Result<usize,String>{
    let mut files=Vec::new();
    let mut bytes=Vec::new();
    let mut rows=Vec::new();
    for diag in &report.diagnostics {
        for fix in &diag.fixes {
            for f in &fix.files{
                rows.extend([fix.applicability as u32,u32::try_from(bytes.len()).unwrap(),u32::try_from(f.file.len()).unwrap()]);
                files.push(f);
                bytes.extend_from_slice(f.file.as_bytes());
            }
        }
    }
    let mut order=vec![0;files.len()];
    let mut ends=vec![0;files.len()];
    let n=cli_k::machine::cli_apply_machine_fixes(&bytes,&rows,&mut order,&mut ends).unwrap();
    let mut applied=0;
    let mut i=0;
    while i<usize::try_from(n).unwrap(){
        let f=files[order[i]as usize];
        let complete=|stage,ok,data:&str| -> Result<(),String> {
            let mut dst=vec![0;128];
            loop {
                let status=cli_k::machine::cli_machine_file(stage,ok,f.file.as_bytes(),f.revision.as_bytes(),
                    data.as_bytes(),&mut dst).unwrap();
                match status {
                    -4|-5=>return Ok(()),
                    -1=>{
                        let size=(dst.len()*2).min(u32::MAX as usize);
                        assert!(size>dst.len());
                        dst.resize(size,0);
                    },
                    _=>{
                        dst.truncate(usize::try_from(status).unwrap());
                        return Err(String::from_utf8(dst).unwrap());
                    }
                }
            }
        };
        let mut current=match std::fs::read_to_string(&f.file){
            Ok(text)=>{complete(0,true,&text)?;text},
            Err(e)=>{complete(0,false,&e.to_string())?;unreachable!()},
        };
        let end=ends[i]as usize;
        let batch=order[i..end].iter().flat_map(|&index|files[index as usize].replacements.iter().cloned()).collect();
        let count=apply_replacements(&mut current,batch);
        if count!=0{
            let result=std::fs::write(&f.file,current);
            complete(1,result.is_ok(),&result.err().map(|e|e.to_string()).unwrap_or_default())?;
            applied+=count;
        }
        i=end;
    }
    Ok(applied)
}
