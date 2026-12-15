            let mut admission = || self.inspect_credentials(name, expected, &mut open);
            let mut lock = Some(lock_parent);
            let mut observed = None;
            let mut current = None;
            let mut fault = None;
            let mut guard = None;
            let mut step = 0;
            let mut state = 0;
            loop {
                step = crate::k::sec_recover(step, state, expected.is_some()).map_err(crate::store_error)?;
                state = 0;
                match step {
                    1 | 5 => {
                        let value = match admission() {
                            Ok(item) => {
                                state = u32::from(matches!(item, CredentialDirectory::Exposed(..)));
                                Some(item)
                            }
                            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                                fault = Some(e);
                                state = 2;
                                None
                            }
                            Err(e) => return Err(e.into()),
                        };
                        if step==1 {observed=value} else {current=value}
                    }
                    2 => guard=Some(self.pin()?),
                    3 => lock.take().unwrap()(guard.as_ref().unwrap())?,
                    4 => self.check_credential_parent(name)?,
                    6 => match fs::unlinkat(&self.0,name,AtFlags::REMOVEDIR) {
                        Err(rustix::io::Errno::NOTEMPTY | rustix::io::Errno::EXIST) => state=1,
                        r => r.map_err(io::Error::from)?,
                    }
                    7 => {
                        let Some(CredentialDirectory::Exposed(exposure,pin))=current.take() else { unreachable!() };
                        drop(pin);
                        self.remove(&exposure.name())?;
                    }
                    8 => state=u32::from(!self.mkdir_child(name)?),
                    9 => current=Some(CredentialDirectory::Private(Self::open_private(Some(self),name,None)?.0)),
                    10 | 11 => {
                        let Some(CredentialDirectory::Private(directory))=current.as_ref() else { unreachable!() };
                        if step==10 {
                            self.remove(&Exposure::from_metadata(&directory.0.metadata()?).name())?;
                        } else {
                            directory.check_credential_directory(self)?;
                        }
                    }
                    12 => {
                        let Some(CredentialDirectory::Private(directory))=current else { unreachable!() };
                        drop(guard);
                        drop(observed);
                        return Ok(directory)
                    }
                    13 => return Err(exposed_credentials().into()),
                    14 => return Err(moved().into()),
                    _ => return Err(fault.unwrap().into())
                }
            }
