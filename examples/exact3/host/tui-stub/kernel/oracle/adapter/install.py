from pathlib import Path

def install(src, span):
    path = src/"kernel_override.rs"
    s = span(path.read_text(), "#[inline]\nfn checked_i32(", "fn install_ibx_prelude(",
             Path("kernel/oracle/adapter/dispatch.rs").read_text())
    s = span(s, "        let cap_needed =", "        if reusable {", """
        let cap=slot.as_ref().map_or(0, |(_,n)|*n);
        let live=slot.as_ref().and_then(|(r,_)|vm.read_host_root(r)).and_then(|v|v.as_ptr()).is_some_and(|ptr|{
            let ab=unsafe{&*(vm.heap.ptr_to_raw(ptr) as *const ArrayBufferCell)};
            vm.heap.ept.is_live(ab.ept_handle,EPT_KIND_BUFFER)
        });
        let mut size=[0];
        let decision=ffi::tui_kernel_buffer(needed as u64,cap as u64,live,&mut size).unwrap();
        if decision==2 {return Err("kernel buffer capacity overflow".into())}
        let reusable=decision==1;""")
    s = s.replace("let alloc_cap = cap_needed.next_power_of_two().max(256);", "let alloc_cap=size[0] as usize;")
    start=s.index("        match res {\n            Ok(written) => {\n                if elapsed_us >")
    s = s[:start]+"""
        let mut current=self.slow_streak.load(Ordering::Acquire);
        let action=loop {
            let mut state=[current as u64,0,0,0];
            let code=ffi::tui_kernel_finish(&mut state,u32::from(res.is_err()),elapsed_us).unwrap();
            match self.slow_streak.compare_exchange_weak(current,state[0] as u32,Ordering::AcqRel,Ordering::Acquire){
                Ok(_)=>break code,
                Err(observed)=>current=observed,
            }
        };
        match action {
            0=>res,
            1=>{self.trip(res.as_ref().unwrap_err().clone());res},
            2=>{
                let msg=format!("raster kernel exceeded {}ms budget for {SLOW_STREAK_LIMIT} consecutive frames ({:.1}ms) — auto-disabled (C11 fallback)",SLOW_FRAME_US/1000,elapsed_us as f64/1000.0);
                self.trip(msg.clone());
                Err(msg)
            }
            _=>unreachable!()
        }
    }
}
"""
    path.write_text(s)
