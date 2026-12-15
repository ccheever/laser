                let mut _lock=None;
                let mut directory=None;
                let mut file=None;
                let mut pin=None;
                let mut error=None;
                let (mut op,mut status)=(0,0);
                loop {
                    op=delivery_k::collection::del_retire(op,status).unwrap();
                    if op==9 {break;}
                    if op==10 {return Err(Error::StaleRelease);}
                    if op==11 {return Err(error.unwrap());}
                    let completion=(||->Result<u32>{
                        match op {
                            1=>_lock=Some(self.transaction()?),
                            2=>return Ok((self.retention_checkpoint()?!=checkpoint) as u32),
                            3=>{
                                directory=releases.child(&name)?;
                                return Ok(directory.is_none() as u32);
                            },
                            4=>{
                                file=directory.as_ref().unwrap().open_file(PIN,true)?;
                                return Ok(file.is_none() as u32);
                            },
                            5=>{
                                pin=record::try_lock(file.take().unwrap(),false)?;
                                return Ok(pin.is_none() as u32);
                            },
                            6=>releases.rename(&name,&retired,&name)?,
                            7=>releases.sync()?,
                            8=>retain_manifest(&mut keep,directory.as_ref().unwrap(),digest,None)?,
                            _=>unreachable!(),
                        }
                        Ok(0)
                    })();
                    status=completion.unwrap_or_else(|e|{error=Some(e);2});
                }
                drop(pin);
