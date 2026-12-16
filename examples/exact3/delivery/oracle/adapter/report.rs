    pub(crate) fn report_unhealthy_launch(&mut self,id:BootId,reason:&str,schema_version:u32,now_ms:u64)
        ->Result<Launch>{
        let mut _lock=None;
        let mut boot=None;
        let mut quarantine=None;
        let mut op=0;
        let mut error=None;
        let mut stage=0;
        let mut first=0;
        loop {
            op=delivery_k::lifecycle::del_report(op,error.is_some(),stage,first,now_ms,quarantine.is_some()).unwrap();
            match op{
                7=>{
                    let b:BootRecord=boot.unwrap();
                    return Ok(Launch{active:b.selection(),boot_id:None,activation_epoch:b.activation})
                },
                8=>return Err(Error::BootStage),
                9=>return Err(Error::BootTime),
                10=>return Err(Error::Schema("recovery cannot read on-disk state")),
                11=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        let (l,b,_)=self.lock_boot(None)?;
                        _lock=Some(l);
                        boot=Some(b);
                    },
                    2=>{
                        let p=pack_attempt(self.owned_attempt(boot.as_mut().unwrap(),id)?);
                        stage=p.stage as u32;
                        first=p.first;
                    },
                    3=>quarantine=self.demote(boot.as_mut().unwrap(),reason,schema_version)?,
                    4=>record::write(&self.quarantine_path(boot.as_ref().unwrap().quarantine),quarantine.as_ref().unwrap())?,
                    5=>self.write_boot(boot.as_ref().unwrap())?,
                    6=>self.launch_owner=None,
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }
