    let mut rows=vec![0;3];
    let count=loop {
        match crate::fs_ffi::cli_fs_modes(modes.as_bytes(),&mut rows).unwrap() {
            -1 => rows.resize((rows.len()*2).min(u32::MAX as usize),0),
            -3 => {
                let pin=&modes[rows[0] as usize..rows[1] as usize];
                eprintln!("contract forma eval: `{pin}`: a mode is `axis=value`, each axis once");
                return ExitCode::from(2);
            }
            n=>break usize::try_from(n).unwrap(),
        }
    };
    let pins:Vec<_>=rows.chunks_exact(3).take(count).map(|r|(
        &modes[r[0] as usize..r[1] as usize], &modes[r[1] as usize+1..r[2] as usize]
    )).collect();
