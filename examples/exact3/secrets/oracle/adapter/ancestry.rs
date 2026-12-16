    let mut canonical = PathBuf::new();
    let mut id = None;
    let mut trace = None;
    let mut same = false;
    let mut step = 0;
    loop {
        step = crate::k::sec_ancestry(step, path != canonical, same).unwrap();
        match step {
            1 => canonical = path.canonicalize()?,
            2 => {
                id = Some(file_identity(directory.file())?);
                same = Some(path_identity(&canonical)?) == id;
            }
            3 => {
                let mut state=SymlinkTraversal::new()?;
                symlink_traversal(path,&canonical,&mut state,false)?;
                trace=Some(state);
            }
            4 => sync_ancestry(&canonical, directory, sync)?,
            5 => {
                use std::os::unix::ffi::OsStrExt;
                let t = trace.as_mut().unwrap();
                let mut synced = crate::Table::default();
                for ancestor in canonical.ancestors() {
                    synced.visit(ancestor)?;
                }
                let mut bytes=Vec::new();
                let mut index=0;
                while t.path(index,&mut bytes)? {
                    index+=1;
                    let entry=Path::new(std::ffi::OsStr::from_bytes(&bytes));
                    for ancestor in entry.ancestors().skip(1) {
                        if synced.visit(ancestor)? {
                            sync(open_parent(ancestor)?.file())?;
                        }
                    }
                }
            }
            6 => {
                let t=trace.as_mut().unwrap();
                symlink_traversal(path,&canonical,t,true)?;
                same=t.0.trace_same(0).map_err(trace_error)?==1;
            }
            7 => same = path.canonicalize()? == canonical,
            8 => same = Some(path_identity(&canonical)?) == id,
            9 => return Ok(()),
            _ => return Err(directory::moved()),
        }
    }
