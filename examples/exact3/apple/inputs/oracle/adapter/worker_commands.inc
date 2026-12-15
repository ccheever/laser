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
#[allow(unused_mut)]
let mut wake = false;
let mut completed = 0;
loop {
    let op = crate::k::ai_commands(enabled,completed).unwrap();
    match op {
        0 => return wake,
        #[cfg(exact_mac_modules)]
        1 => wake |= self.publish_modules(),
        #[cfg(any(test,feature="worker-haptics"))]
        2 => wake |= self.publish_haptics(),
        #[cfg(all(exact_host_appkit,exact_core_product))]
        4 => wake |= self.publish_window_intents(),
        #[cfg(feature="clipboard-writer")]
        8 => {
            let mut writes = Vec::new();
            self.loaded.engine.take_clipboard_writes(|s| writes.push(s.to_owned()));
            let mut meta = self.meta.0.lock().unwrap();
            let n = meta.clipboard.len() as u32;
            let total = crate::k::ai_queue_size(meta.closed,n as u64,writes.len() as u64).unwrap();
            if total > n as u64 {
                wake |= n == 0;
                meta.clipboard.append(&mut writes);
            }
        }
        _ => unreachable!(),
    }
    completed |= op;
}
// @exact_worker_take_clipboard
if crate::k::ai_take(!raw.is_null(),emit.is_some(),1).unwrap()==0 {return}
let s=&*raw.cast::<WorkerSession>();
let writes=std::mem::take(&mut s.meta.0.lock().unwrap().clipboard);
let count=crate::k::ai_take(true,true,writes.len() as u64).unwrap();
for text in writes.into_iter().take(count as usize) {
    emit.unwrap()(context,text.as_ptr(),text.len());
}
