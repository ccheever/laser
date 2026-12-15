    let mut name=None;
    let mut dir_owned=None;
    let mut op=0;
    let mut valid=false;
    loop {
        op=crate::k::aw_mount_text(op,valid,!save_dir.is_null()).unwrap();
        match op {
            1=>{
                // SAFETY: mount_c lends the buffers until this call returns.
                name=unsafe {with_utf8(surface_name,surface_name_len,str::to_owned)};
                valid=name.is_some();
            }
            2=>{
                // SAFETY: the directory loan is optional and scoped to mount_c.
                dir_owned=unsafe {with_utf8(save_dir,save_dir_len,|s|Path::new(s).to_path_buf())};
                valid=dir_owned.is_some();
            }
            3=>break,
            4|5=>return ExactWorldHandle::ended(aw_message(op-3),wake),
            _=>unreachable!(),
        }
    }
    let name_owned=name.unwrap();
