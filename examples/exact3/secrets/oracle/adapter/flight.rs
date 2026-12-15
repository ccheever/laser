        check_name(name)?;
        let root = &self.backend.dir;
        let mut parent: Option<Directory> = None;
        let mut file = None;
        let mut exists = false;
        let mut same = false;
        let mut step = 0;
        let mut bytes = [0; 73];
        let size =
            crate::k::sec_flight_name(name.as_bytes(), &mut bytes).map_err(crate::store_error)?;
        let leaf = std::str::from_utf8(&bytes[..size as usize]).map_err(crate::store_error)?;
        loop {
            step = crate::k::sec_flight(step, exists, same).map_err(crate::store_error)?;
            match step {
                1 => exists = check_entry(root, true)?,
                2 => {
                    create_private_dir(root, &mut File::sync_all)?;
                }
                3 => parent = Some(Directory::open(root)?),
                4 => parent
                    .as_ref()
                    .unwrap()
                    .check_credential_parent(OAUTH_DIR.as_ref())?,
                5 => file = Some(parent.as_ref().unwrap().open_flight_marker(leaf)?),
                6 => lock_file(file.as_ref().unwrap(), Instant::now())?,
                7 => {
                    let reopened = parent.as_ref().unwrap().open_flight_marker(leaf)?;
                    same = file_identity(&reopened)? == file_identity(file.as_ref().unwrap())?;
                }
                8 => prune_superseded_flights(parent.as_ref().unwrap(), name),
                9 => return Ok(Flight::new(file.unwrap())),
                _ => return Err(SecretError::Busy),
            }
        }
