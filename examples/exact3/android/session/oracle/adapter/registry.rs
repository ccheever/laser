mod registry {
    include!(env!("ANDROID_REGISTRY"));
}
fn registry() -> registry::host::Session {
    let mut owner=registry::host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    owner
}

impl Presentation {
    pub fn drain_buffer(&mut self,env:&mut Env<'_>)->Result<jobject> {
        if self.drain.need_drain(0).unwrap() {
            let record=reported(env,crate::session_drain(&mut self.session))?.control_record();
            if self.drain.begin(0,record.len() as u64).unwrap() {
                assert!(self.drain.stage(0,&record).unwrap());
            }
        }
        let result=publish(env,&mut self.drain);
        self.drain.complete(0,result.is_ok()).unwrap();
        result
    }
}

pub fn control_buffer(env:&mut Env<'_>,drain:&Drain)->Result<jobject> {
    let mut owner=registry();
    let bytes=drain.control_record();
    if owner.begin(0,bytes.len() as u64).unwrap() {
        assert!(owner.stage(0,&bytes).unwrap());
    }
    publish(env,&mut owner)
}

fn publish(env:&mut Env<'_>,owner:&mut registry::host::Session)->Result<jobject> {
    let len=owner.length(0).unwrap();
    let length=reported(env,crate::ffi::and_buffer(len).unwrap().then(||jint::try_from(len).unwrap())
        .ok_or_else(||"drain notifications before they exceed a direct buffer".into()))?;
