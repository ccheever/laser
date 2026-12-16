    pub(crate) fn begin_launch_locked(
        &mut self, lock: record::Lock, before: BootRecord, schema_version:u32, prior:PriorTermination,
    )->Result<Launch>{
        let (_lock,mut boot,binary)=self.check_binary(lock,before,Some(schema_version))?;
        let owner=self.launch_owner.as_ref();
        let mut s=[0u64;20];
        s[1]=matches!(binary,BinarySelection::EmbeddedOnly) as u64;
        s[2]=matches!(binary,BinarySelection::Changed{..}) as u64;
        s[3]=boot.active.is_some() as u64;
        s[4]=owner.is_some() as u64;
        let pending=boot.pending.as_ref();
        s[5]=pending.map_or(0,|p|pack_attempt(p).stage);
        s[16]=owner.map_or(0,|o|o.activation);
        s[17]=boot.activation;
        s[18]=owner.map_or(0,|o|o.id.0);
        s[19]=pending.map_or(0,|p|p.id.0);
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

    fn transition(&mut self,id:BootId,now:u64,action:u32)->Result<()> {
        let mut lock=None;
        let mut boot=None;
        let mut row=[delivery_k::boot::DelAttempt::default()];
        let mut op=0;
        let mut error=None;
        let mut marked=false;
        loop {
            op=delivery_k::boot::del_boot_change(&mut row,action,op,now,error.is_some(),marked).unwrap();
            match op {
                6=>return Ok(()),
                7=>return Err(error.unwrap()),
                8=>return Err(Error::BootStage),
                9=>return Err(Error::BootTime),
                _=>{}
            }
            error=(||->Result<()>{
                match op {
                    1=>{
                        let (l,b,_)=self.lock_boot(None)?;
                        lock=Some(l);
                        boot=Some(b);
                    },
                    2=>{
                        let b=boot.as_mut().unwrap();
                        let request=row[0].request;
                        row[0]=pack_attempt(self.owned_attempt(b,id)?);
                        row[0].request=request;
                        row[0].abnormal=b.abnormal.into();
                        row[0].stable=b.stable as u64;
                    },
                    3=>marked=self.marker_crashed(id,row[0].first)?,
                    4=>{
                        let s=row[0];
                        let b=boot.as_mut().unwrap();
                        b.abnormal=s.abnormal as u8;
                        b.stable=s.stable!=0;
                        b.pending.as_mut().unwrap().stage=match s.stage {
                            0=>BootStage::Closed,
                            1=>BootStage::PreFirstPixel{armed:s.armed!=0,crashed:s.crashed!=0},
                            2=>BootStage::PostFirstPixel{crashed:s.crashed!=0,first_pixel_ms:s.first},
                            _=>unreachable!(),
                        };
                        self.write_boot(b)?;
                    },
                    5=>{drop(lock.take()); self.launch_owner=None;},
                    _=>unreachable!(),
                }
                Ok(())
            })().err();
        }
    }
