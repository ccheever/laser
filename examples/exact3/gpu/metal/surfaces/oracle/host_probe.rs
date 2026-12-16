fn host_check(w:[u64;6]){
    let words=w.map(|x|x as u32);
    let id=|i:usize|AdapterIdentity{backend:words[i],vendor:words[i+1],device:words[i+2]};
    let mut out=[0;320];
    let n=a::gm_surfaces_wrong_device(&words,&mut out).unwrap();
    let text=wrong(id(0),id(3));
    assert_eq!(&out[..n as usize],text.as_bytes(),"identity {words:?}");
}
