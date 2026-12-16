        let mut clock=[0;2];
        assert!(scenario_k::sc_clock(tick_before.0,tick_after.0,&mut clock).unwrap());
        let [advanced,through]=clock;
        let mut phase=0;
        let mut failure=None::<String>;
        let mut hashes=[0;4];
        loop{
            phase=scenario_k::sc_after(phase,committed,follow_reference,self.reference.is_some(),self.recorder.is_some(),failure.is_none(),hashes[0],hashes[1],hashes[2],hashes[3]).unwrap();
            match phase{
                0=>return Ok(advanced),
                7=>return Err(failure.unwrap()),
                8=>{
                    let reference=self.reference.as_ref().unwrap();
                    let difference=first_difference(&reference.save(),&self.sim.save())
                        .map_err(|e|e.to_string())?.map(|d|d.describe(&self.registration)).unwrap_or_else(||run_text!(21));
                    return Err(run_text!(17,tick_after.0,difference))
                }
                _=>{}
            }
            failure=(||->Result<(),String>{
                match phase{
                    1=>{self.reference.as_mut().unwrap().step(1);}
                    2=>{self.sim.confirm(Tick(through)).map_err(|e|e.to_string())?;}
                    3=>{self.reference.as_mut().unwrap().confirm(Tick(through)).map_err(|e|e.to_string())?;}
                    4=>{
                        let reference=self.reference.as_ref().unwrap();
                        hashes=[self.sim.hash(),self.sim.emitted_digest(),reference.hash(),reference.emitted_digest()];
                    }
                    5=>{
                        let recorded=self.reference.as_ref().unwrap_or(&self.sim);
                        #[cfg(debug_assertions)]
                        let recorded=if self.fault==Some(ScenarioFault::ObserveLoadedHistory){&self.sim}else{recorded};
                        self.recorder.as_mut().unwrap().observe(recorded).map_err(|e|e.to_string())?;
                    }
                    6=>{
                        let counters=self.sim.counters();
                        self.samples.push(Default::default());
                        let row=std::slice::from_mut(self.samples.last_mut().unwrap());
                        assert!(scenario_k::sc_sample_put(row,0,self.sim.tick().0,counters.rows_written(),
                            counters.rows_propagated(),counters.pages_copied(),uploaded_before,
                            self.renderer.counters().bytes_uploaded).unwrap());
                    }
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
