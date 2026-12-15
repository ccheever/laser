// @call
if crate::k::ai_callback(false, self.wake.is_some(), self.drop_fn.is_some()).unwrap() == 1 {
    unsafe { (self.wake.unwrap())(self.ctx as *mut c_void) }
}
// @drop
if crate::k::ai_callback(true, self.wake.is_some(), self.drop_fn.is_some()).unwrap() == 2 {
    unsafe { (self.drop_fn.unwrap())(self.ctx as *mut c_void) }
}
// @publish_host_commands
let enabled = u32::from(cfg!(exact_mac_modules))
    | (u32::from(cfg!(any(test,feature="worker-haptics"))) << 1)
    | (u32::from(cfg!(all(exact_host_appkit,exact_core_product))) << 2)
    | (u32::from(cfg!(feature="clipboard-writer")) << 3);
let mut state = 0;
loop {
    let op = crate::k::ai_commands(enabled,state).unwrap();
    #[allow(unreachable_code,unused_variables)]
    let wake = match op {
        0 => return crate::k::ai_woken(state).unwrap(),
        #[cfg(exact_mac_modules)]
        1 => self.publish_modules(),
        #[cfg(any(test,feature="worker-haptics"))]
        2 => self.publish_haptics(),
        #[cfg(all(exact_host_appkit,exact_core_product))]
        4 => self.publish_window_intents(),
        #[cfg(feature="clipboard-writer")]
        8 => {
            let mut writes = Vec::new();
            self.loaded.engine.take_clipboard_writes(|s| writes.push(s.to_owned()));
            let n = writes.len() as u64;
            match crate::k::ai_batch(false,false,0,n).unwrap() {
                0 => false,
                1 => {
                    let (mut meta,op)=access(self.meta.0.lock(),false,n,|m|(m.closed,m.clipboard.len()));
                    match op {
                        0 => false,
                        action @ (2|3) => {
                            meta.clipboard.append(&mut writes);
                            action==2
                        }
                        _ => unreachable!(),
                    }
                }
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    };
    state = crate::k::ai_progress(state,op,wake).unwrap();
}
// @exact_worker_take_clipboard
if crate::k::ai_take(!raw.is_null(),emit.is_some(),1).unwrap()==0 {return}
let s = &*raw.cast::<WorkerSession>();
let writes = {
    let (mut guard,op)=super::commands::access(s.meta.0.lock(),true,0,|m|(m.closed,m.clipboard.len()));
    assert_eq!(op,4);
    std::mem::take(&mut guard.clipboard)
};
let mut slot = 0;
loop {
    slot = crate::k::ai_next(slot,writes.len() as u64).unwrap();
    if slot==0 {return}
    let text = &writes[usize::try_from(slot).unwrap()-1];
    emit.unwrap()(context,text.as_ptr(),text.len());
}
