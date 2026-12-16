            let mut step = 0;
            let mut observed = false;
            let id = exposure.identity;
            let prior = expected.unwrap_or(id);
            loop {
                step = crate::k::sec_inspect(step, metadata.mode(), observed, expected.is_some(),
                    id.device, id.index, prior.device, prior.index).unwrap();
                match step {
                    1 => self.record_acl_exposure(&file, &exposure)?,
                    2 => record_directory_exposure(&file)?,
                    3 => self.record_exposure(&exposure)?,
                    4 => observed = entry_exists(&file, EXPOSURE_FILE)?,
                    5 => observed = self.has_exposure(&exposure)?,
                    6 => return Ok(CredentialDirectory::Private(Self(file))),
                    7 => return Ok(CredentialDirectory::Exposed(exposure, Some(file))),
                    8 => fs::fchmod(&file, PRIVATE)?,
                    _ => return Err(moved()),
                }
            }
