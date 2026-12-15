    fn visit(&self, view: &mut View, settings: &Settings, prepare: bool) -> Option<ViewReport> {
        let mut phase=0;
        let mut attached=false;
        let mut target=Some(view);
        loop {
            phase=crate::kv::gc_views_visit(phase,prepare,attached,false).unwrap();
            match phase {
                1=>self.whole(),
                2=>attached=target.as_deref_mut().unwrap().attach(self),
                3|4=>{
                    let view=target.take().unwrap();
                    let step=phase==4;
                    let mut tick=view.tick();
                    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                    {
                        tick.bake=self.scopes.bake;
                        tick.look_rows=self.scopes.look_rows.as_deref();
                    }
                    let read_only=self.world.store.read_only();
                    let run=loop {
                        phase=crate::kv::gc_views_visit(phase,prepare,attached,false).unwrap();
                        match phase {
                            5=>(self.calls.view)(&self.read(),&mut tick),
                            6=>break tick.finish(&self.read(),settings,step),
                            _=>unreachable!(),
                        }
                    };
                    drop(read_only);
                    phase=crate::kv::gc_views_visit(phase,prepare,attached,false).unwrap();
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

