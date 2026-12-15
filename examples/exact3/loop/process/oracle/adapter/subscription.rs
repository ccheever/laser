pub(crate) struct Interrupts(
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    [Option<signal_hook::SigId>;2],
    [u32;6],
);

impl Interrupts {
    pub(crate) fn new() -> std::io::Result<Self> {
        let mut guard=Self(Default::default(),[None,None],[0;6]);
        let mut op=k::ffi::lo_process_subscription(0,&mut guard.2).unwrap();
        while op!=0 {
            let signal=match op {1=>libc::SIGINT,2=>libc::SIGTERM,_=>unreachable!()};
            guard.1[op as usize-1]=Some(signal_hook::flag::register(signal,guard.0.clone())?);
            op=k::ffi::lo_process_subscription(1,&mut guard.2).unwrap();
        }
        Ok(guard)
    }

    fn pending(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(crate) fn check(&self) -> Result<(),String> {
        if self.pending() {return Err(lo_failure(107));}
        Ok(())
    }
}

impl Drop for Interrupts {
    fn drop(&mut self) {
        loop {
            let op=k::ffi::lo_process_subscription(2,&mut self.2).unwrap();
            if op==0 {break;}
            signal_hook::low_level::unregister(self.1[op as usize-1].take().unwrap());
        }
    }
}
