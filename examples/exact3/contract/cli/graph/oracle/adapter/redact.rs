    let path=dir.to_string_lossy();
    let mut dst=vec![0;message.len()];
    let mut offset=0;
    loop {
        let end=dst.len().min(offset+u32::MAX as usize);
        let n=cli_k::redact::cli_graph_redact(message.as_bytes(),path.as_bytes(),public.as_bytes(),offset as u64,&mut dst[offset..end]).unwrap();
        let needed=usize::try_from(n).unwrap();
        if needed<=end {
            dst.truncate(needed);
            return String::from_utf8(dst).unwrap()
        }
        dst.resize(needed,0);
        offset=end;
    }
