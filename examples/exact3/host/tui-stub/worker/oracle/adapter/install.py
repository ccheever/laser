from pathlib import Path


def install(src, span):
    path = src/"worker.rs"
    s = path.read_text()
    s = span(s, "        !st.ticket_to_source.is_empty()", "\n    }", "        st.query(false)&1!=0")
    s = span(s, "            *st.in_flight_by_source", "            st.ticket_to_source",
             "            st.step(&call.source,2,false,false);")
    s = span(s, "            if let Some(src) = st.ticket_to_source.remove(t)", "        if st.trailing_all", """
            if let Some(src)=st.ticket_to_source.remove(t){
                rewake |= st.step(&src,0,false,false)==1;
            }
        }""")
    s = span(s, "            if st.ticket_to_source.remove(&settled.cap.ticket())", "            out.push((settled.cap", """
            if st.ticket_to_source.remove(&settled.cap.ticket()).is_some(){
                rewake |= st.step(&settled.source,0,false,false)==1;
            }""")
    s = span(s, "        if st.dirty_all {", "    #[cfg(unix)]\n    fn wake_fd", """
        let all=std::mem::take(&mut st.dirty_all);
        let mut ready=Vec::new();
        if all {
            let valid=self.valid_resource_sources.lock().unwrap();
            let discarded:Vec<_>=st.dirty_sources.difference(&valid).cloned().collect();
            for name in discarded { st.step(&name,1,true,false); }
            for name in valid.iter() {
                if st.step(name,1,true,true)==2 {ready.push(name.clone());}
            }
        }else{
            let dirty:Vec<_>=st.dirty_sources.iter().cloned().collect();
            for name in dirty{
                if st.step(&name,1,false,false)==2{ready.push(name);}
            }
        }
        (!ready.is_empty()).then_some(ready)
    }""")
    s = span(s, "        if self.pending_replies.load(Ordering::Acquire) > 0 {", "    fn surfaces(", """
        let pending=self.pending_replies.load(Ordering::Acquire)>0;
        self.coalescer.lock().unwrap().query(pending)&2!=0
    }""")
    s = span(s, "        if !host.calls().has_in_flight_or_dirty()", "        thread::sleep(", """
        match crate::tui_abi::ffi::tui_worker_settle(host.calls().has_in_flight_or_dirty(),
            host.calls().should_quit(),Instant::now()>=deadline).unwrap(){
            0=>return Ok(()),
            1=>(),
            2=>return Err("timed out waiting for async TS calls to settle".into()),
            _=>unreachable!()
        }""")
    path.write_text(s+"\n"+Path("worker/oracle/adapter/state.rs").read_text())
