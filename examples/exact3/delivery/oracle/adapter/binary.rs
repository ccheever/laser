    pub(crate) fn check_binary(&self,lock:record::Lock,before:BootRecord,schema:Option<u32>)
       ->Result<(record::Lock,BootRecord,BinarySelection)>{
        let mut lease=Some(lock);
        let mut b=before.clone();
        let mut recovery=None;
        let mut receipt=None;
        let mut abi=0;
        let mut job=[0;3];
        let mut op=0;
        let mut compatible=false;
        let mut error=None;
        loop{
            op=delivery_k::startup::del_binary(&mut job,op,error.is_some(),before.binary==self.binary,
                    before.active.is_some(),before.healthy.is_some(),compatible,
                    schema.is_none_or(|v|self.embedded.reads(v)),abi,self.envelope.runtime_abi).unwrap();
            match op {
                11=>return Ok((lease.unwrap(),before,BinarySelection::Current)),
                12=>{
                    b.binary=self.binary;
                    return Ok((lease.unwrap(),b,BinarySelection::Changed{_recovery_pin:recovery}));
                },
                13=>return Ok((lease.unwrap(),before,BinarySelection::EmbeddedOnly)),
                14=>return Err(Error::Schema("embedded bundle cannot read on-disk state")),
                15=>return Err(Error::StaleRelease),
                16=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>drop(lease.take()),
                    2=>{
                        let r=self.release_receipt(b.active.unwrap())?;
                        abi=r.runtime_abi;
                        receipt=Some(r);
                    },
                    3=>{
                        let h=b.healthy.unwrap();
                        compatible=self.release_receipt(h).is_ok_and(|r|self.compatible(h,&r,schema));
                    },
                    4=>b.healthy=None,
                    5=>compatible=self.compatible(b.active.unwrap(),receipt.as_ref().unwrap(),schema),
                    6=>{
                        recovery=self.verify_recovery(b.healthy.unwrap()).ok();
                        compatible=recovery.is_some();
                    },
                    7=>b.healthy=None,
                    8=>{
                        b.active=b.healthy.take();
                        b.stable=b.active.is_some();
                        b.next_activation()?;
                    },
                    9=>lease=Some(self.transaction()?),
                    10=>compatible=self.boot_record()?==before,
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }

