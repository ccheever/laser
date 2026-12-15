    fn views_run(&mut self, settings:&Settings, prove:bool) -> Result<PresentReport, PresentMismatch> {
        let mut proof=None;
        let mut report=None;
        let mut difference=None;
        let mut phase=0;
        loop {
            phase=crate::kv::gc_sim_present(phase,cfg!(debug_assertions),prove,false,false,difference.is_some()).unwrap();
            match phase {
                1=>{
                    #[allow(unused_mut)]
                    let (mut looks,mut scopes)=(self.looks.clone(), self.scopes.clone());
                    scopes.settings=None;
                    #[cfg(debug_assertions)]
                    scopes.faults.set(0);
                    #[cfg(all(test, debug_assertions))]
                    {
                        if self.scopes.faults.get() & (1 << crate::PresentFault::RepackProof as u32)!=0{
                            looks.repack_proof();
                        }
                        assert!(self.looks.storage_matches(&looks),"proof clone preserves storage");
                    }
                    proof=Some((looks,scopes,self.world.breaks.borrow().clone()));
                }
                2=>{
                    self.whole();
                    let read=Read{world:&self.world,epochs:&self.epochs,recorder:None};
                    report=Some(present::present(read,&mut self.looks,&mut self.scopes,settings,self.calls.present,None));
                }
                #[cfg(debug_assertions)]
                3=>crate::warn::after_present(self,report.as_ref().unwrap()),
                4=>{
                    let (looks,scopes,breaks)=proof.as_mut().unwrap();
                    present::present(self.read(),looks,scopes,settings,self.calls.present,Some(std::mem::take(breaks)));
                }
                5=>difference=self.looks.first_unlike(&proof.as_ref().unwrap().0),
                6=>return Ok(report.unwrap()),
                7=>{
                    let (owner,id)=difference.unwrap();
                    let name=self.world.schema.name(id);
                    let bytes=name.unwrap_or_default().as_bytes();
                    let mut dst=vec![0;bytes.len().max(18)];
                    let n=crate::kv::gc_views_look_name(name.is_some(),bytes,id,&mut dst).unwrap();
                    assert_ne!(n,u32::MAX);
                    dst.truncate(n as usize);
                    let look=String::from_utf8(dst).unwrap();
                    return Err(PresentMismatch{owner,look});
                }
                _=>unreachable!(),
            }
        }
    }

    pub fn present(&mut self, settings:&Settings)->PresentReport {
        #[cfg(debug_assertions)]
        let prove=settings.prove_present;
        #[cfg(not(debug_assertions))]
        let prove=false;
        self.views_run(settings,prove).unwrap_or_else(|e|panic!("{e}"))
    }

    pub fn present_all(&mut self, settings:&Settings)->Result<PresentReport,PresentMismatch>{
        self.views_run(settings,true)
    }

