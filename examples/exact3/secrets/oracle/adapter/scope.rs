            let mut step = 0;
            let mut observed = false;
            loop {
                step = crate::k::sec_scope(step, metadata.mode(), observed).unwrap();
                match step {
                    1 => parent.record_acl_exposure(&self.0, &exposure)?,
                    2 => record_directory_exposure(&self.0)?,
                    3 => parent.record_exposure(&exposure)?,
                    4 => observed = entry_exists(&self.0, EXPOSURE_FILE)?,
                    5 => observed = parent.has_exposure(&exposure)?,
                    6 => return Ok(()),
                    7 => return Err(exposed_credentials()),
                    _ => {
                        return Err(io::Error::other(
                            "set credential directory permissions to 0700 and reopen the store",
                        ))
                    }
                }
            }
