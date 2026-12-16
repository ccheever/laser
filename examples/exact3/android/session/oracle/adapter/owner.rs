mod retained {
    include!(env!("ANDROID_OWNER"));
}
struct Baked(retained::host::Session);
// SAFETY: this specific generated owner holds only numeric fields and
// heap bytes. No borrowed pointer or thread-local callback survives a
// method. A Mutex serializes every call, including the copy for Ibex.
unsafe impl Send for Baked {}
impl Baked {
    fn new(bytes: &[u8])->Result<std::sync::Mutex<Self>,String>{
        let mut session=retained::host::Session::new(1).map_err(|e|format!("plan storage: {e:?}"))?;
        session.create(0).map_err(|e|format!("plan slot: {e:?}"))?;
        if !session.retain(0,bytes).unwrap(){return Err("plan storage exhausted".into())}
        Ok(std::sync::Mutex::new(Self(session)))
    }
}
impl App {
    #[cfg(feature="ibex-carrier")]
    fn baked(&self)->Vec<u8>{
        let mut owner=self.bytes.lock().unwrap();
        let mut dst=vec![0;owner.0.length(0).unwrap() as usize];
        assert!(owner.0.copy(0,&mut dst).unwrap());
        dst
    }
}
fn message(code:u32)->String {
    let mut dst=[0;128];
    let n=ffi::and_message(code,&mut dst).unwrap() as usize;
    assert!(n!=0 && n<=dst.len());
    String::from_utf8(dst[..n].to_vec()).unwrap()
}
