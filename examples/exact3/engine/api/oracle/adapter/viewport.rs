fn ea_error(code:u32)->Result<(),&'static str> {
    if code==0 {return Ok(())}
    // Borrow immutable storage generated from the K declarations. Check
    // the bytes on every call, including a repeated error in the same slot.
    let mut buf=[0;128];
    let n=usize::try_from(ea_k::ea_view_message(code,&mut buf).unwrap()).unwrap();
    let text=EA_MESSAGES.iter().copied().find(|s|s.as_bytes()==&buf[..n])
        .expect("K returned a message without static storage");
    Err(text)
}

fn ea_default_sample(empty:bool) -> ViewportSample {
    let mut w=[0u32;55];
    assert!(ea_k::ea_view_default(empty,&mut w).unwrap());
    ea_unpack(w)
}

fn ea_project(op:u32,w:[u32;55])->ViewportSample {
    let mut dst=[0;55];
    assert!(ea_k::ea_view_project(op,&w,&mut dst).unwrap());
    ea_unpack(dst)
}
