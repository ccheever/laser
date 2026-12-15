        let mut job=[0;5];
        let (mut op,mut status,mut reply)=(0,0,0);
        let mut names=Vec::new();
        let mut lock=None;
        let mut error=None;
        loop {
            op=delivery_k::collection::del_collect(&mut job,op,status,reply).unwrap();
            if op==10 {return Ok(job[3] as usize);}
            if op==11 {return Err(error.unwrap());}
            if op==12 {return Err(Error::StaleRelease);}
            let index=job[1] as usize;
            reply=0;
            let completion=(||->Result<u32>{
                match op {
                    1=>{names=blobs.names()?;reply=names.len().try_into().unwrap();}
                    2=>lock=Some(self.transaction()?),
                    3=>reply=(self.retention_checkpoint()?==checkpoint) as u32,
                    4=>{
                        let name=&names[index];
                        let valid=delivery_k::collection::del_digest_name(name.as_encoded_bytes()).unwrap();
                        reply=(valid && !keep.contains(name.to_str().unwrap())) as u32;
                    },
                    5=>match blobs.unlink_file(&names[index]){
                        Ok(())=>{},
                        Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(1),
                        Err(e)=>return Err(e.into()),
                    },
                    6=>blobs.sync()?,
                    7=>drop(lock.take()),
                    _=>unreachable!(),
                }
                Ok(0)
            })();
            status=completion.unwrap_or_else(|e|{error=Some(e);2});
        }
    }

    fn collect_temps(&self,trash:&Transfer)->Result<()> {
        let tmp=trash.parent();
        let retired=trash.dir.ensure("tmp")?;
        for name in tmp.names()? {
            let mut _lock=None;
            let mut dir=None;
            let mut pin=None;
            let mut lease=None;
            let mut error=None;
            let (mut op,mut status)=(0,0);
            loop {
                op=delivery_k::collection::del_temp_action(op,status).unwrap();
                if op==7 {break;}
                if op==8 {return Err(error.unwrap());}
                let completion=(||->Result<u32>{
                    match op {
                        1=>_lock=Some(self.transaction()?),
                        2=>match tmp.child(&name){
                            Ok(entry)=>{dir=entry;return Ok(dir.is_none() as u32);}
                            Err(Error::Io(e)) if is_leaf(&e)=>return Ok(2),
                            Err(e)=>return Err(e),
                        },
                        3=>{
                            pin=dir.as_ref().unwrap().open_file(PIN,true)?;
                            return Ok(pin.is_none() as u32);
                        },
                        4=>{
                            lease=record::try_lock(pin.take().unwrap(),false)?;
                            return Ok(lease.is_none() as u32);
                        },
                        5=>{
                            drop(dir.take());
                            match tmp.rename(&name,&retired,&name){
                                Ok(())=>{},
                                Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(1),
                                Err(e)=>return Err(e.into()),
                            }
                        },
                        6=>tmp.sync()?,
                        _=>unreachable!(),
                    }
                    Ok(0)
                })();
                status=completion.unwrap_or_else(|e|{error=Some(e);3});
            }
            drop(lease);
        }
        Ok(())
    }
