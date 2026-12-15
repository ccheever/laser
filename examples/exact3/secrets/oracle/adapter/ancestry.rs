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
            3 => trace = Some(symlink_traversal(path, &canonical)?),
            4 => sync_ancestry(&canonical, directory, sync)?,
            5 => {
                let t = trace.as_ref().unwrap();
                let mut synced = crate::Table::default();
                for ancestor in canonical.ancestors() {
                    synced.visit(ancestor)?;
                }
                for entry in t
                    .links
                    .iter()
                    .map(|e| &e.0)
                    .chain(t.detours.iter().map(|e| &e.0))
                {
                    for ancestor in entry.ancestors().skip(1) {
                        if synced.visit(ancestor)? {
                            sync(open_parent(ancestor)?.file())?;
                        }
                    }
                }
            }
            6 => same = Some(symlink_traversal(path, &canonical)?) == trace,
            7 => same = path.canonicalize()? == canonical,
            8 => same = Some(path_identity(&canonical)?) == id,
            9 => return Ok(()),
            _ => return Err(directory::moved()),
        }
    }
