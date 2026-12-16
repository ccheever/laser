    let mut keys=Vec::new();
    let mut paths=Vec::new();
    for (path,_) in &edit.overlays {
        let bytes=edit_path_bytes(path);
        paths.extend([u32::try_from(keys.len()).unwrap(),u32::try_from(bytes.len()).unwrap()]);
        keys.extend(bytes);
    }
    let mut pairs=vec![0;paths.len()+2];
    let mut request=[0;5];
    assert!(k::ses_edit_compile(edit_path_bytes(&edit.path),&keys,&paths,mapped,&mut vec![0;paths.len()],&mut pairs,&mut request).unwrap());
    assert_eq!(request[1],1);
    let mut texts=Vec::new();
    for pair in pairs[..request[4] as usize*2].chunks_exact(2) {
        let path=match pair[0] {
            2=>&edit.path,
            n=>&edit.overlays[n as usize-3].0,
        };
        let text=match pair[1] {
            1=>&edit.after,
            n=>&edit.overlays[n as usize-2].1,
        };
        texts.push((path.clone(),text.clone()));
    }
    let mapped=match request[0] {
        1=>false,
        2=>true,
        _=>unreachable!(),
    };
