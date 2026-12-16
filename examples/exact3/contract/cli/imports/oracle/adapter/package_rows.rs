    let unique=|paths:Vec<&Path>|{
        let (roots,_)=super::members::key_rows(true,paths.iter().map(|p|p.as_os_str().as_encoded_bytes()));
        let mut kept=vec![0;roots.len()];
        let n=cli_k::cli_packages(&roots,&mut kept).unwrap();
        kept.truncate(usize::try_from(n).unwrap());
        kept
    };
    let manifests=unique(read.iter().map(PathBuf::as_path).collect());
    let read=manifests.iter().map(|&i|read[i as usize].clone()).collect();
    let selected=unique(all.iter().map(|p|p.root.as_path()).collect());
    let all=selected.iter().map(|&i|all[i as usize].clone()).collect();
