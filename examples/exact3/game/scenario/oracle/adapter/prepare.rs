        let offsets=inputs.iter().map(|i|i.after).collect::<Vec<_>>();
        let mut phase=0;
        let mut checkpoint=None;
        let mut kept=None;
        let mut reference=None;
        let mut cursors=None;
        let mut rows=None;
        let mut failure=None;
        loop{
            phase=scenario_k::sc_prepare(phase,ticks,&offsets,failure.is_none()).unwrap();
            match phase{
                0=>break,
                1=>checkpoint=Some(self.sim.checkpoint()),
                2=>kept=Some(self.views.iter().map(View::keep).collect::<Vec<_>>()),
                3=>{
                    let mut sim=checkpoint.as_ref().unwrap().open();
                    sim.hold_confirmation();
                    reference=Some(sim);
                }
                4=>cursors=Some((Delivery::new(reference.as_ref().unwrap().lifetime()),Delivery::new(self.sim.lifetime()),self.sim.tick())),
                5=>{
                    #[cfg(debug_assertions)]
                    let unchecked=self.fault==Some(ScenarioFault::RollbackCapacityUnchecked);
                    #[cfg(not(debug_assertions))]
                    let unchecked=false;
                    match if unchecked{Ok(Vec::with_capacity(ticks as usize))}else{reserved(ticks)} {
                        Ok(v)=>rows=Some(v),
                        Err(e)=>failure=Some(e)
                    }
                }
                12=>return Err(failure.unwrap()),
                17=>return Err(sc_rollback_message(17,0,"","")),
                _=>unreachable!()
            }
        }
        let checkpoint=checkpoint.unwrap();
        let mut uninterrupted=reference.unwrap();
        let (mut uninterrupted_delivery,mut speculative_delivery,start)=cursors.unwrap();
        let mut expected=rows.unwrap();
