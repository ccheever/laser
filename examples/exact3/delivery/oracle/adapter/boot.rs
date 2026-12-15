    pub(crate) fn begin_launch_locked(
        &mut self, lock: record::Lock, before: BootRecord, schema_version:u32, prior:PriorTermination,
    )->Result<Launch>{
        let (_lock,mut boot,binary)=self.check_binary(lock,before,Some(schema_version))?;
        let owner=self.launch_owner.as_ref().filter(|o|o.activation==boot.activation);
        let mut s=[0u64;16];
        s[1]=matches!(binary,BinarySelection::EmbeddedOnly) as u64;
        s[2]=matches!(binary,BinarySelection::Changed{..}) as u64;
        s[3]=boot.active.is_some() as u64;
        s[4]=owner.is_some() as u64;
        s[5]=owner.zip(boot.pending.as_ref()).is_some_and(|(o,p)|p.id==o.id && !matches!(p.stage,BootStage::Closed)) as u64;
        s[6]=self.embedded.reads(schema_version) as u64;
        s[7]=boot.active.is_some_and(|a|a.schema.reads(schema_version)) as u64;
        s[8]=boot.abnormal.into();
        s[9]=boot.last_boot_id;
        s[10]=s[3];
        let mut lease=None;
        let mut quarantine=None;
        let (mut op,mut reply)=(0,0);
        let mut error=None;
        loop {
            op=delivery_k::boot::del_begin(&mut s,op,error.is_some(),reply).unwrap();
            match op {
                8=>{
                    let boot_id=match s[12] {
                        1=>Some(self.launch_owner.as_ref().unwrap().id),
                        2=>{
                            let id=BootId(s[9]);
                            if let Some(lease)=lease {
                                self.launch_owner=Some(LaunchOwner{activation:boot.activation,id,_lease:lease});
                            } else {
                                self.launch_owner.as_mut().unwrap().id=id;
                            }
                            Some(id)
                        },
                        _=>{self.launch_owner=None;None}
                    };
                    let active=if s[3]==0 {ActiveRelease::Embedded} else {boot.selection()};
                    return Ok(Launch{active,boot_id,activation_epoch:boot.activation})
                },
                9=>return Err(Error::Schema("embedded bundle cannot read on-disk state")),
                10=>return Err(Error::Schema("selected release cannot read on-disk state")),
                11=>return Err(Error::BootIdExhausted),
                12=>return Err(Error::StaleBoot),
                13=>return Err(error.unwrap()),
                _=>{}
            }
            reply=0;
            let completion=(||->Result<()>{
                match op {
                    1|4=>{
                        lease=self.launch_lease(boot.activation)?;
                        reply=lease.is_some() as u32;
                    },
                    2=>reply=match &boot.pending {
                        Some(p)=>self.abnormal(p,prior)? as u32,
                        None=>2,
                    },
                    3=>{
                        quarantine=self.demote(&mut boot,"abnormal-exits",schema_version)?;
                        if quarantine.is_some(){
                            reply=1+boot.active.is_some() as u32;
                            if reply==1 {drop(lease.take());}
                        }
                    },
                    5=>{
                        boot.abnormal=s[8] as u8;
                        if s[12]==2 {
                            let id=BootId(s[9]);
                            boot.last_boot_id=s[9];
                            if s[14]!=0 {boot.failed_recovery=Some(id);}
                            boot.pending=Some(Attempt{id,stage:BootStage::PreFirstPixel{armed:true,crashed:false}});
                        }
                    },
                    6=>record::write(&self.quarantine_path(boot.quarantine),quarantine.as_ref().unwrap())?,
                    7=>self.write_boot(&boot)?,
                    _=>panic!("invalid boot request {op}"),
                }
                Ok(())
            })();
            error=completion.err();
        }
    }

    fn transition(&self,id:BootId,now:u64,action:u32)->Result<()> {
        self.change_boot(id,|boot,attempt|{
            let mut s=pack_attempt(attempt);
            s[4]=boot.abnormal.into();
            s[5]=boot.stable as u64;
            let mut result=delivery_k::boot::del_boot_change(&mut s,action,now,false,false).unwrap();
            if result==3 {
                let marked=self.marker_crashed(id,s[3])?;
                result=delivery_k::boot::del_boot_change(&mut s,action,now,true,marked).unwrap();
            }
            match result {
                0=>{},
                1=>return Err(Error::BootStage),
                2=>return Err(Error::BootTime),
                _=>unreachable!(),
            }
            boot.abnormal=s[4] as u8;
            boot.stable=s[5]!=0;
            attempt.stage=match s[0] {
                0=>BootStage::Closed,
                1=>BootStage::PreFirstPixel{armed:s[1]!=0,crashed:s[2]!=0},
                _=>BootStage::PostFirstPixel{crashed:s[2]!=0,first_pixel_ms:s[3]},
            };
            Ok(())
        })
    }
