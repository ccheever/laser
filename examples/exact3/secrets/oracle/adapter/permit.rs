                let mut step = 0;
                let mut allowed = false;
                loop {
                    step = crate::k::sec_permit(step, allowed, stage.is_some())
                        .map_err(|e| io::Error::other(format!("{e:?}")))?;
                    match step {
                        1 => self.confirm_attachment(&mut sync_ancestry)?,
                        2 => allowed = permit(),
                        3 => self.check_scope()?,
                        4 => self.check_attachment()?,
                        5 => {
                            let (name, file) = stage.unwrap();
                            self.directory.check_credential_stage(name, file)?;
                        }
                        6 => return Ok(true),
                        7 => return Ok(false),
                        _ => unreachable!(),
                    }
                }
