        let mut pin = lock_store(&self.pin, deadline)?;
        let root = &self.backend.dir;
        let path = root.join(OAUTH_DIR);
        let (mut opener, mut locker) = (Some(open_root), Some(lock_file));
        let mut parent: Option<Directory> = None;
        let mut directory: Option<Directory> = None;
        let mut canonical: Option<std::path::PathBuf> = None;
        let mut marker = None;
        let mut held = None;
        let (mut id, mut attachment) = (None, None);
        let mut binding = vec![0; 86];
        let (mut exists, mut same) = (false, false);
        let mut step = 0;
        loop {
            step =
                crate::k::sec_lease(step, exists, pin.is_some(), same).map_err(crate::store_error)?;
            let base = parent.as_ref();
            let dir = directory.as_ref();
            match step {
                1 => {
                    check_entry(root, true)?;
                }
                2 => exists = check_entry(&path, true)?,
                3 => {
                    create_private_dir(root, &mut sync)?;
                }
                4 => parent = Some(opener.take().unwrap()(root)?),
                5 | 11 => base.unwrap().check_credential_parent(OAUTH_DIR.as_ref())?,
                6 => canonical = Some(root.canonicalize()?),
                7 => {
                    if let Some(container) = canonical.as_ref().unwrap().parent() {
                        open_parent(container)?;
                    }
                }
                8 => {
                    directory = Some(base.unwrap().open_credentials(
                        OAUTH_DIR.as_ref(),
                        pin.as_ref().map(|p| p.identity),
                        |f| self::lock_file(f, deadline),
                    )?)
                }
                9 => {
                    id = Some(file_identity(dir.unwrap().file())?);
                    same = pin.as_ref().map(|p| p.identity) == id;
                }
                10 => locker.take().unwrap()(dir.unwrap().file(), deadline)?,
                12 => dir.unwrap().check_credential_directory(base.unwrap())?,
                13 => {
                    let a = file_identity(base.unwrap().file())?;
                    attachment = Some(a);
                    let i = id.unwrap();
                    let n = crate::k::sec_binding(i.device, i.index, a.device, a.index, &mut binding)
                        .map_err(crate::store_error)?;
                    binding.truncate(n as usize);
                }
                14 => {
                    marker = dir
                        .unwrap()
                        .open_bound_marker(LEASE_FILE, &binding, LEASE_STAGE)?
                }
                15 | 18 => dir
                    .unwrap()
                    .check_attachment(&path, id.unwrap(), attachment.unwrap())?,
                16 => confirm_ancestry(root, base.unwrap(), &mut sync)?,
                17 => same = root.canonicalize()? == *canonical.as_ref().unwrap(),
                19 => {
                    let state=Held::new(&binding,canonical.as_ref().unwrap())?;
                    binding=state.marker()?;
                    held=Some(state);
                    marker = Some(record_attachment(
                        dir.unwrap(),
                        marker.take(),
                        &binding,
                        &mut sync,
                    )?);
                }
                20 => dir.unwrap().remove(STAGING_FILE)?,
                21 => sync(dir.unwrap().file()).map_err(super::durability_unknown)?,
                22 => dir
                    .unwrap()
                    .check_marker(LEASE_FILE, marker.as_ref().unwrap(), &binding)?,
                23 => {
                    *pin = Some(DirectoryPin {
                        identity: id.unwrap(),
                        _directory: dir.unwrap().pin()?,
                    })
                }
                24 => {
                    return Ok(FileLease {
                        directory: directory.unwrap(),
                        parent: parent.unwrap(),
                        root,
                        canonical_root: canonical.unwrap(),
                        identity: id.unwrap(),
                        attachment: attachment.unwrap(),
                        held: held.unwrap(),
                        marker: marker.unwrap(),
                        _pin: pin,
                    })
                }
                _ => return Err(moved().into()),
            }
        }
