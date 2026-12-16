fn check_bytes(buf:&[u8]) {
    let mut dst=[0u8;320];
    let mut job=AtBody{size:buf.len() as u64,offset:0};
    assert_eq!(at_window_body(job).unwrap() as usize,buf.len());
    assert_eq!(at_write_body(&mut job,buf,&mut dst[..buf.len()]).unwrap(),!buf.is_empty());
    assert_eq!(job.offset,job.size);
    assert_eq!(&dst[..buf.len()],buf,"{buf:?}");
    let n=at_lossy(buf,&mut dst).unwrap() as usize;
    assert_eq!(String::from_utf8_lossy(buf).as_bytes(),&dst[..n],"{buf:?}");
    let valid=std::str::from_utf8(buf).is_ok();
    assert_eq!(valid,at_location(true,true,buf).unwrap(),"{buf:?}");
    assert_eq!(at_kept(buf,true).unwrap(),if !valid{0}else if buf.is_empty(){5}else{6},"{buf:?}");
    assert_eq!(at_launch(buf).unwrap(),buf==b"GET" || buf==b"POST","{buf:?}");
    let split=buf.len()/2;
    let (name,value)=buf.split_at(split);
    let written=at_pair(name,value,&mut dst).unwrap() as usize;
    assert_eq!(written,buf.len()+2);
    assert_eq!(&dst[..split],name);
    assert_eq!(dst[split],0);
    assert_eq!(&dst[split+1..written-1],value);
    assert_eq!(dst[written-1],0);
}
fn carrier_control(){
    let long = "é@".repeat(22000);
    assert_eq!(stock::carrier_bindings(&long),mixed::carrier_bindings(&long));
    assert!(at_open_error(b"/",b"err",&mut []).unwrap()>0);
    check_bytes(b"GET");
    assert_eq!(at_transfer(0,3,false).unwrap(),5);
    assert_eq!(at_verdict(0,&mut []).unwrap(),8);
    assert_eq!(at_probe(0,&mut []).unwrap(),4);
    assert_eq!(at_debug_body(&[255],&mut []).unwrap(),5);
    assert!(at_debug(b"[]",b"{}",b"[]",b"1",b"2",b"3",false,&mut []).unwrap()>0);
    assert_eq!(at_texts(b"",b"",b"",b"",b"",b"",&mut []).unwrap(),2);
    assert!(at_state(b"{}",b"[]",b"null",&mut []).unwrap()>0);
    assert_eq!(at_link(1).unwrap(),2);
    assert_eq!(at_ceiling().unwrap(),1048576);
    assert_eq!(at_reply(true,2).unwrap(),4);
    assert_eq!(at_poll(3,false).unwrap(),4);
    assert!(at_change(true,true,0).unwrap());
    assert!(at_free(true,1).unwrap());
}
