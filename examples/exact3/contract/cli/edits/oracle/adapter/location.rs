fn original_location(before:&str,after:&str,mut error:SyntaxError)->SyntaxError {
    let mut old=vec![0;128];
    let mut new=vec![0;128];
    let mut stack=vec![0;128];
    let mut meta=[0;3];
    let mut dst=vec![0;128];
    let at=error.span;
    loop {
        let n=cli_k::location::cli_edits_location(before.as_bytes(),after.as_bytes(),error.message.as_bytes(),
            at.line,at.col,at.end_col,&mut old,&mut new,&mut stack,&mut meta,&mut dst).unwrap();
        if n == -1 {
            let size=(old.len()*2).min(u32::MAX as usize);
            assert!(size>old.len());
            old.resize(size,0);
            new.resize(size,0);
            stack.resize(size,0);
            dst.resize(size,0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        error.message=String::from_utf8(dst).unwrap();
        error.span=Span::at(meta[0],meta[1],meta[2],0);
        return error;
    }
}
