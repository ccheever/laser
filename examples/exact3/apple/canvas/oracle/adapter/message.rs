fn canvas_message(kind:u32, verdict:u32, value:&str) -> String {
    let mut owner=canvas_worker::host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    let mut out=vec![0;value.len()+128];
    let len=owner.message(0,kind,verdict,value.as_bytes(),&mut out).unwrap();
    assert!(len>0 && len<=out.len() as u64);
    out.truncate(len as usize);
    String::from_utf8(out).unwrap()
}
