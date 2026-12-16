thread_local! {
    static RESERVATIONS: Cell<[u64;2]> = const { Cell::new([0,0]) };
}
pub(super) struct DeviceThread {
    // Recovery in lib.rs reads this immutable projection.
    pub(super) host: bool,
    owner: gm_surface_slots::GmDeviceThread,
}
impl DeviceThread {
    fn reservation(owner:&mut gm_surface_slots::GmDeviceThread,host:bool,release:bool) -> u32 {
        let mut state=RESERVATIONS.get();
        let main = host && !release && MainThreadMarker::new().is_some();
        let code = gm_surface_slots::gm_surfaces_reserve(owner,&mut state,host,main,release).unwrap();
        RESERVATIONS.set(state);
        code
    }
    pub fn claim(host: bool) -> Result<Rc<Self>, String> {
        let mut owner=gm_surface_slots::GmDeviceThread::default();
        match Self::reservation(&mut owner,host,false) {
            0 => Ok(Rc::new(Self {host:owner.host!=0,owner})),
            1 => Err("frame thread already owns a device; fix: detach and drop it first".into()),
            2 => Err("host device needs a frame thread; fix: make it off main".into()),
            _ => unreachable!(),
        }
    }
}
impl Drop for DeviceThread {
    fn drop(&mut self) {
        let _=Self::reservation(&mut self.owner,self.host,true);
    }
}
