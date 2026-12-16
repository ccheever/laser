fn quote_style(text:&str)->String {
    let mut dst=vec![0;128];
    loop {
        let n=cli_k::wire::cli_edits_quote(text.as_bytes(),&mut dst).unwrap();
        if n == -1 {
            let size=(dst.len()*2).min(u32::MAX as usize);
            assert!(size>dst.len());
            dst.resize(size,0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
