
impl WorkerCore {
    fn advance_input(&mut self, mode:u32, url:Option<&str>, viewport:Option<Viewport>)
        -> (Option<Verdict>,Option<Result<String,Refusal>>)
    {
        let mut cursor=[0];
        let mut done=0;
        let mut seed=None;
        let mut result=None;
        let mut opened:Option<Result<String,Refusal>>=None;
        loop {
            let request=crate::k::ai_advance(&mut cursor,mode,done,cfg!(exact_mac_modules),
                cfg!(all(exact_host_appkit,exact_native)),seed.is_some(),
                opened.as_ref().is_some_and(|r|r.is_ok())).unwrap();
            match request {
                0=>return (result,opened),
                1=>self.apply_pending_fixtures(),
                2=>self.advance_loader_clock(),
                3=>result=Some(self.loaded.run()),
                #[cfg(exact_mac_modules)]
                4=>self.modules.committed(result.unwrap()),
                #[cfg(all(exact_host_appkit,exact_native))]
                5=>self.finish_window_input(result.unwrap()),
                6=>{self.loaded.settle(self.loaded.now());}
                7=>self.loaded.forget_turns(self.loaded.next_turn_index()),
                8=>self.refresh_meta(),
                9=>self.new_input(),
                10=>seed=self.pending_kept_seed.lock().unwrap().take(),
                11=>opened=Some(self.loaded.open(url.unwrap())),
                12=>opened=Some(self.loaded.open_kept(url.unwrap(),seed.as_deref().unwrap())),
                13=>result=Some(self.loaded.resize(viewport.unwrap())),
                #[cfg(all(exact_host_appkit,exact_native))]
                14=>self.requests.geometry(result.unwrap()),
                _=>unreachable!(),
            }
            done=u32::try_from(request).unwrap();
        }
    }
}

impl PublishedMeta {
    fn input_publication(&mut self,op:u32,worker:bool)->i32 {
        let mut state=[self.ready_cond as u64,self.closed as u64,self.publish_seq];
        let request=crate::k::ai_publish(&mut state,op,cfg!(exact_host_appkit),worker).unwrap();
        self.ready_cond=state[0]!=0;
        self.closed=state[1]!=0;
        self.publish_seq=state[2];
        request
    }
}
