    let s=error.span;
    let mut meta=[0;3];
    let mut dst=vec![0;128];
    let mut stack=vec![0;128];
    let count=hole.map_or(u32::MAX,|h|u32::try_from(h.candidates.len()).unwrap());
    let candidate=hole.and_then(|h|h.candidates.first()).map_or("",String::as_str);
    let mut tmp=vec![0;128];
    loop {
        let n=cli_k::suggest::cli_edits_suggest(error.id.as_bytes(),text.as_bytes(),s.line,s.col,s.end_col,error.message.as_bytes(),
            count,candidate.as_bytes(),&mut stack,&mut meta,&mut dst,&mut tmp).unwrap();
        if n==0 { break; }
        if n == -1 {
            let size=(dst.len()*2).min(u32::MAX as usize);
            assert!(size>dst.len());
            dst.resize(size,0);
            stack.resize(size,0);
            tmp.resize(size,0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        let title=dst.split_off(meta[2] as usize);
        return vec![single_edit_fix(String::from_utf8(title).unwrap(),FixApplicability::PossiblyWrong,
            file_display,text,meta[0] as usize,meta[1] as usize,String::from_utf8(dst).unwrap())];
    }
    fixes
}
