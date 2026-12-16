    let s=error.span;
    let mut meta=[0;3];
    let mut dst=vec![0;128];
    let mut tmp=vec![0;128];
    loop {
        let n=cli_k::renames::cli_edits_renames(error.id.as_bytes(),text.as_bytes(),s.line,s.col,s.end_col,error.message.as_bytes(),
            &mut meta,&mut dst,&mut tmp).unwrap();
        if n==0 { break; }
        if n == -1 {
            let size=(dst.len()*2).min(u32::MAX as usize);
            assert!(size>dst.len());
            dst.resize(size,0);
            tmp.resize(size,0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        let title=dst.split_off(meta[2] as usize);
        return vec![single_edit_fix(String::from_utf8(title).unwrap(),FixApplicability::MachineApplicable,
            file_display,text,meta[0] as usize,meta[1] as usize,String::from_utf8(dst).unwrap())];
    }
