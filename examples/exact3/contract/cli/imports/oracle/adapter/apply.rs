pub(crate) fn apply(src: &str, lines: &[UseLine]) -> String {
    let mut text = Vec::new();
    let mut words = Vec::new();
    for l in lines {
        text.extend_from_slice(l.text.as_bytes());
        words.extend([l.line.is_some() as u32, l.line.unwrap_or(0), text.len().try_into().unwrap()]);
    }
    let mut dst = vec![0; (src.len()+text.len()+lines.len()).min(u32::MAX as usize)];
    loop {
        let n=cli_k::cli_apply_uses(src.as_bytes(),&text,&words,&mut dst).unwrap();
        if n != -1 {
            dst.truncate(n.try_into().unwrap());
            return String::from_utf8(dst).unwrap();
        }
        let next=(dst.len()*2+1).min(u32::MAX as usize);
        assert!(next>dst.len());
        dst.resize(next,0);
    }
}
