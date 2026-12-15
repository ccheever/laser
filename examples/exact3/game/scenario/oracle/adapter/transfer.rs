        let mut st=[0;2];
        let mut save=Vec::new();
        let mut loaded=None::<Sim>;
        let mut diff=None::<String>;
        let mut previous=None::<Sim>;
        let mut views=Vec::<View>::new();
        let mut kept=Vec::new();
        let mut same=true;
        let mut failure=None::<String>;
        #[cfg(debug_assertions)]
        let (skip,replace)=(self.fault==Some(ScenarioFault::DropKeptView),self.fault==Some(ScenarioFault::AdvanceReplacementOnSecondLoad)&&self.reference.is_some());
        #[cfg(not(debug_assertions))]
        let (skip,replace)=(false,false);
        loop{
            let req=scenario_k::sc_transfer(&mut st,u32::try_from(self.views.len()).expect("length exceeds field width"),failure.is_none(),diff.is_some(),same,skip,self.reference.is_some(),replace).unwrap();
            let i=st[1] as usize;
            match req{
                0=>return Ok(save.len()),
                12=>return Err(failure.unwrap()),
                13=>return Err(run_text!(17,loaded.as_ref().unwrap().tick().0,diff.unwrap())),
                14=>return Err(run_text!(18)),
                _=>{}
            }
            failure=(||->Result<(),String>{
                match req {
                    1=>self.collect()?,
                    2=>{
                        save=self.sim.save();
                        let mut sim=Sim::load_with::<G>(&save,&self.source).map_err(|e|e.to_string())?;
                        sim.hold_confirmation();
                        loaded=Some(sim);
                    }
                    3=>diff=first_difference(&save,&loaded.as_ref().unwrap().save()).map_err(|e|e.to_string())?.map(|d|d.describe(&self.registration)),
                    4=>{
                        kept=self.views.iter().map(|v|Some(v.keep())).collect();
                        previous=Some(std::mem::replace(&mut self.sim,loaded.take().unwrap()));
                        views=self.specs.iter().map(ViewStart::make).collect();
                    }
                    5=>same=views[i].id()==self.views[i].id(),
                    6=>{
                        let item=kept[i].take().unwrap().transfer(previous.as_ref().unwrap(),&self.sim).map_err(str::to_owned)?;
                        views[i].put_back(&self.sim,item).map_err(str::to_owned)?;
                    }
                    7=>self.views=std::mem::take(&mut views),
                    8=>{
                        self.reference=previous.take();
                        if replace{self.reference.as_mut().unwrap().step(1);}
                    }
                    9=>{
                        self.delivery=Delivery::new(self.sim.lifetime());
                        self.sim.deliver(&mut self.delivery,Policy::Live).map_err(|e|e.to_string())?;
                    }
                    10=>self.refresh_picture(),
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
