#[allow(unsafe_code)]
pub fn android_window(owner: &Owner) -> AndroidWindow {
    let mut job=crate::k::AsBridge::default();
    let mut reference=None;
    let mut window=None;
    loop {
        match crate::k::as_bridge(&mut job,false,0).unwrap(){
            1=>reference=Some(std::mem::ManuallyDrop::new(owner.clone())),
            2=>{
                // SAFETY: transfer the reference acquired by this request.
                let owned=reference.take().unwrap();
                window=Some(unsafe{AndroidWindow::from_owned_raw(owned.ptr().cast())});
            }
            4=>return window.unwrap(),
            _=>unreachable!()
        }
    }
}

#[allow(unsafe_code)]
pub fn api_level() -> u32 {
    let mut name=[0u8;21];
    let mut value=[0u8;92];
    assert!(crate::k::as_query(&mut name,&mut value).unwrap());
    // SAFETY: K supplied a terminated key and the full property buffer.
    unsafe { libc::__system_property_get(name.as_ptr().cast(),value.as_mut_ptr().cast()) };
    crate::k::as_sdk(&value).unwrap()
}

#[allow(unsafe_code)]
pub unsafe fn jni_on_load<L: Library>(vm: *mut RawJavaVm) -> i32 {
    let mut job=crate::k::AsBridge::default();
    let mut rc=0;
    loop {
        match crate::k::as_bridge(&mut job,true,rc).unwrap(){
            // SAFETY: JNI_OnLoad supplies its live VM on the loader thread.
            3=>rc=unsafe{exact_android_shell::android::register::<HostedProduct<L>>(vm)},
            4=>return job.result,
            _=>unreachable!()
        }
    }
}
