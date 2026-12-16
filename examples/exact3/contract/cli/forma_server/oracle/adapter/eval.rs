    let prefix=contract_lower::params::PREFIX.as_bytes();
    let mut line=vec![0;64];
    for token in &folding.tokens {
        let name=token.name.as_bytes();
        if crate::fs_ffi::cli_fs_eval(name,prefix,&[],false,&mut []).unwrap()==0 {continue;}
        let Some(value)=folding.value(&token.name,tuple) else { continue };
        let css=value.css();
        loop {
            let n=crate::fs_ffi::cli_fs_eval(name,prefix,css.as_bytes(),true,&mut line).unwrap();
            if n>=0 {
                print!("{}",std::str::from_utf8(&line[..n as usize]).unwrap());
                break;
            }
            assert!(n== -1 && line.len()<u32::MAX as usize);
            line.resize(line.len().saturating_mul(2).min(u32::MAX as usize),0);
        }
    }
