    let flat=super::split_map::flat(files);
    let mut paths=vec![];
    let mut requests=vec![];
    let mut bytes=0usize;
    for (_,file) in documents {
        if let Some(r)=activations.get(file) {
            requests.extend([u32::try_from(paths.len()).unwrap(),u32::try_from(file.len()).unwrap(),
                u32::try_from(r.start).unwrap(),u32::try_from(r.end).unwrap()]);
            paths.extend_from_slice(file.as_bytes());
            bytes=bytes.checked_add(r.len()).expect("activation bytes");
        }
    }
    let mut scripts=vec![0;bytes];
    let written=split_k::web_split_activations(&flat,&paths,&requests,&mut scripts).unwrap();
    assert_eq!(written,i64::try_from(bytes).unwrap(),"missing file or invalid activation range");
    let mut source=scripts.as_slice();
