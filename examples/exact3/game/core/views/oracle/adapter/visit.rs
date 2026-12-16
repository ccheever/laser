    fn visit(&self, view: &mut View, settings: &Settings, prepare: bool) -> Option<ViewReport> {
        let mut run_state=crate::kv::GcViewsVisit::default();
        let mut attached=false;
        let mut target=Some(view);
        loop {
            let phase=crate::kv::gc_views_visit_next(&mut run_state,prepare,attached).unwrap();
            match phase {
                1=>self.whole(),
                2=>attached=target.as_deref_mut().unwrap().attach(self),
                3|4=>{
                    let view=target.take().unwrap();
                    let mut tick=view.tick();
                    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                    {
                        tick.bake=self.scopes.bake;
                        tick.look_rows=self.scopes.look_rows.as_deref().map(crate::LookRows::views_loan);
                    }
                    let read_only=self.world.store.read_only();
                    let run=loop {
                        let phase=crate::kv::gc_views_visit_next(&mut run_state,prepare,attached).unwrap();
                        match phase {
                            5=>(self.calls.view)(&self.read(),&mut tick),
                            6=>break tick.finish(&self.read(),settings,run_state.step),
                            _=>unreachable!(),
                        }
                    };
                    drop(read_only);
                    let phase=crate::kv::gc_views_visit_next(&mut run_state,prepare,attached).unwrap();
                    assert_eq!(phase,7);
                    let work=self.world.store.work();
                    return Some(view.apply(run,work.fault(Fault::CameraForgetsBefore),
                        work.fault(Fault::ViewKeepsLooks)));
                }
                8=>return None,
                _=>unreachable!(),
            }
        }
    }

    pub fn view(&self, view: &mut View, settings: &Settings) -> ViewReport {
        self.visit(view,settings,false).unwrap()
    }

    pub fn prepare_view(&self, view: &mut View, settings: &Settings) {
        self.visit(view,settings,true);
    }

