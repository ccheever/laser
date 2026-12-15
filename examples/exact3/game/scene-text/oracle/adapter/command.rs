    let mut pool=Vec::new();
    let mut ends=Vec::new();
    for arg in args {
        pool.extend_from_slice(arg.as_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
    }
    let mut slots=[0;7];
    if st_k::st_args(&pool,&ends,false,&mut slots).unwrap()!=0 {
        eprintln!("{USAGE}");
        return 2;
    }
    let get=|i:usize| (slots[i]!=0).then(||&args[slots[i] as usize]);
    let (out,looks,rust,package)=(get(1),get(2),get(3),get(4));
    let assets=get(5).map(|from|(from,&args[slots[5] as usize+1]));
    let no_assets=slots[6]!=0;
