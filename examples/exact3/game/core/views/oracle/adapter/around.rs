        self.whole();
        let mut cursor=[0;5];
        let mut count=0;
        let mut proceed=true;
        let mut report=None;
        let mut readers=None;
        loop {
            let op=crate::kv::gc_sim_advance_around(&mut cursor,count,self.world.tick,
                self.is_paused(),proceed).unwrap();
            match op {
                1 => for v in views.iter_mut() {
                    #[cfg(all(test, debug_assertions))]
                    if v.seeded(crate::view::tests::Fault::LateAttach) {continue;}
                    self.prepare_view(v,settings);
                },
                2 => count=self.unpaused_steps(n),
                3 => proceed=around(self,false),
                4 => self.step_settings(settings,1),
                5 => proceed=around(self,true),
                6 => {
                    #[cfg(all(test, debug_assertions))]
                    if self.is_paused() {
                        for v in views.iter_mut() {
                            if v.seeded(crate::view::tests::Fault::PauseOrder) {
                                v.step_rig(&self.read(),settings);
                            }
                        }
                    }
                    #[cfg(debug_assertions)]
                    let duplicate=self.input.fault==Some(crate::input::InputFault::DuplicatePresent);
                    #[cfg(not(debug_assertions))]
                    let duplicate=false;
                    report=Some(self.present(settings));
                    readers=Some(crate::kv::gc_views_readers(cursor[4]!=0,
                        self.world.store.work().fault(crate::Fault::ReadAfterLastPresent),
                        self.is_paused(),duplicate,count).unwrap());
                }
                7 => if readers.unwrap()&1!=0 { each(self,views); },
                8 => {
                    let mask=readers.take().unwrap_or(1);
                    for bit in [1,2] {
                        if mask&bit==0 {continue;}
                        if bit==2 {
                            self.present(settings);
                            each(self,views);
                        }
                        let _read_only=self.world.store.read_only();
                        for v in views.iter_mut(){v.step_rig(&self.read(),settings);}
                    }
                }
                9 => return report.unwrap(),
                _ => unreachable!(),
            }
        }
