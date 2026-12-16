        let mut command=0;
        let mut shared=None;
        let mut admitted=None;
        let mut sites=None;
        loop {
            command=k::ce_replace_design_plan(command,true,self.session.is_some()).unwrap();
            match command {
                1=>shared=Some(exact_core_plan::PlanRef::new(Plan::decode(bytes).map_err(|e|e.to_string())?)),
                2=>admitted=Some(Admitted::<DATA,SELECT>::new(shared.as_ref().unwrap().clone(),self.links)?),
                3=>{
                    let mut staged=publication::Sites::new(shared.as_ref().unwrap().clone(),
                        admitted.as_ref().unwrap().used(),self.links)?;
                    staged.back_guards=self.view.sites.back_guards;
                    #[cfg(exact_canvas_images)]
                    {staged.portable_symbols=self.view.sites.portable_symbols;}
                    sites=Some(staged);
                }
                4=>self.session.as_mut().unwrap().replace_design_plan(shared.as_ref().unwrap().clone(),
                    self.links,&self.view.sites.roots)?,
                5=>{
                    let mut staged=sites.unwrap();
                    staged.roots=core::mem::take(&mut self.view.sites.roots);
                    self.plan=shared.unwrap();
                    self.admitted=admitted.unwrap();
                    self.view.sites=staged;
                    self.view.last=None;
                    self.view.status.changed(true);
                    return Ok(())
                }
                6=>return Err("open the app before editing".into()),
                _=>unreachable!()
            }
        }
