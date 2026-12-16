    fn blob_checkpoint(&self,id:ReleaseId)->Result<(Stage,record::Checkpoint,TrustCheckpoint,record::Checkpoint)>{
        let mut boot=None;
        let mut trust=None;
        let mut stage=None;
        let mut installed=0;
        let mut epoch=0;
        let mut present=false;
        let mut matching=false;
        let mut op=0;
        let mut error=None;
        loop{
            op=delivery_k::handoff::del_checkpoints(op,error.is_some(),present,matching,installed,epoch).unwrap();
            match op{
                5=>{
                    let (s,sf)=stage.unwrap();
                    let (t,tf)=trust.unwrap();
                    return Ok((s,sf,t,tf));
                },
                6=>return Err(Error::MissingTrust),7=>return Err(Error::StaleRelease),
                8=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        let b=self.boot_record()?;
                        installed=b.installed_stage;
                        boot=Some(b);
                    },
                    2=>{
                        trust=record::Checkpoint::read(&self.root.join("trust.json"),record::TRUST_BYTES)?;
                        present=trust.is_some();
                    },
                    3=>{
                        stage=record::Checkpoint::read::<Stage>(&self.root.join("stage.json"),record::STAGE_BYTES)?;
                        present=stage.is_some();
                        matching=stage.as_ref().is_some_and(|(s,_)|same_release(s.id,id));
                        epoch=stage.as_ref().map_or(0,|(s,_)|s.epoch);
                    },
                    4=>self.check_stage_trust(boot.as_ref().unwrap(),&trust.as_ref().unwrap().0,&stage.as_ref().unwrap().0)?,
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }
