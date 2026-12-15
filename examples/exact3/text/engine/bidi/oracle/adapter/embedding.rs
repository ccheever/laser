    let mut checkpoints=Vec::with_capacity(if emit_checkpoints {n}else{0});
    let mut embedding=[0u32;195];
    let mut byte=0;
    for i in 0..n {
        charge!(work);
        let word=engine_k::te_embed(&mut embedding,base as u32,chars[i] as u32,
            fsi[i].map_or(u32::MAX,|c|c as u32), emit_checkpoints).unwrap();
        assert_ne!(word,u32::MAX);
        levels[i]=word as u8;
        types[i]=TE_CLASSES[((word>>8)&255) as usize];
        byte+=chars[i].len_utf8();
        if word&65536!=0 {checkpoints.push((i,byte));}
    }
