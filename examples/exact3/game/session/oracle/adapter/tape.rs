    fn taped(&mut self,n:u64)->Result<(),Refusal>{
        let mut run=crate::ffi::gs_tape_run(n,self.seeded(Seed::TapeOncePerAdvance),self.seeded(Seed::PresentEachTick)).unwrap();
        let mut failure=None;
        loop{
            match run.action{
                0=>return Ok(()),
                1=>{
                    let tape=self.tape.as_mut().unwrap();
                    let mut around=|sim:&mut Sim,after:bool|{
                        let response=match crate::ffi::gs_tape_phase(after).unwrap(){
                            2=>tape.before(sim),4=>tape.after(sim),_=>unreachable!()
                        };
                        response.map_err(|e|failure=Some(e)).is_ok()
                    };
                    let mut views:Vec<&mut View>=self.views.iter_mut().collect();
                    self.renderer.as_mut().unwrap().advance_around(self.sim.as_mut().unwrap(),&mut views,run.batch,&Settings::default(),&mut around);
                }
                2=>failure=self.tape.as_mut().unwrap().before(self.sim.as_mut().unwrap()).err(),
                3=>self.sync(run.batch),
                4=>failure=self.tape.as_mut().unwrap().after(self.sim.as_mut().unwrap()).err(),
                5=>self.invalidate_view_work(),
                6=>return Err(refusal::content_error(failure.unwrap())),
                7=>panic!("attempt to divide by zero"),
                _=>unreachable!()
            }
            crate::ffi::gs_tape_done(&mut run,failure.is_some()).unwrap();
        }
    }
    pub fn tape(&mut self,make:impl FnOnce(&mut Sim)->Result<Box<dyn Tape>,Fragment>)->Result<Option<Box<dyn Tape>>,Refusal>{
        call!(self,|s|{
            s.ready()?;
            let mut old=s.tape.take();
            let mut make=Some(make);
            let mut next=None;
            let mut failure=None;
            let mut attach_error=None;
            let mut done=0;
            loop{
                done=crate::ffi::gs_attach(done,old.is_some(),s.seeded(Seed::TapeBeforeDetach),s.seeded(Seed::DetachDropsLog),
                    match done{4=>attach_error.is_some(),_=>failure.is_some()},done==3 && next.as_ref().is_some_and(|t:&Box<dyn Tape>|t.supplies()),
                    s.seeded(Seed::SupplyKeepsHeld)).unwrap();
                match done{
                    1=>old.as_mut().unwrap().detach(s.sim.as_ref()),
                    2=>old.as_mut().unwrap().detach(None),
                    3=>match make.take().unwrap()(s.sim_mut()){Ok(t)=>next=Some(t),Err(e)=>failure=Some(e)},
                    4=>attach_error=old.as_mut().unwrap().attach(s.sim_mut()).err(),
                    5=>{s.tape=old;return Err(refusal::content_error(failure.unwrap()))}
                    6=>s.sim_mut().held_moves().clear(),
                    7=>{
                        let t=next.unwrap();
                        s.suspend(t.supplies());
                        s.taped=Some((Self::taped,Self::admit_taped,Self::release_taped));
                        s.tape=Some(t);
                        return Ok(old)
                    }
                    8=>return Err(refusal::content_error(attach_error.unwrap())),
                    _=>unreachable!()
                }
            }
        })
    }
    pub fn untape(&mut self)->Option<Box<dyn Tape>>{
        self.taped=None;
        let plan=crate::ffi::gs_detach(self.tape.is_some(),self.sim.is_some(),self.poisoned,
            self.seeded(Seed::UntapeDropsHeld),self.seeded(Seed::DetachDropsLog)).unwrap();
        if plan&1!=0{self.sim_mut().held_moves().clear();}
        let mut t=self.tape.take()?;
        if plan&2!=0{t.detach(self.sim.as_ref());}
        if plan&4!=0{t.detach(None);}
        if plan&8!=0{self.suspend(false);}
        Some(t)
    }
    fn suspend(&mut self,supplied:bool){
        if crate::ffi::gs_suspend(self.supplied,supplied,self.sim.is_some(),self.restored.is_some()).unwrap(){
            self.restored.unwrap()(self,devices::DeviceTurn::Replace).unwrap();
        }
        self.supplied=supplied;
    }
