fn main(){
    use exact_engine_api::Reply;
    use std::ffi::CString;
    use carrier::*;
    unsafe {
        println!("{}",exact_carrier_body_ceiling());
        for kind in 0..3 {
            let msg=CString::new(vec![0xf0,0x90,0x81,97,0xff]).unwrap();
            let r=exact_carrier_failure(msg.as_ptr(),kind);
            exact_carrier_header(r,msg.as_ptr(),msg.as_ptr());
            exact_carrier_body(r,b"abc".as_ptr(),3);
            println!("{:?}",Box::from_raw(r.cast::<Reply>()));
        }
        for status in [0,200,65535] {
            let r=exact_carrier_response(status);
            let key=CString::new("x").unwrap();
            let value=CString::new("aé").unwrap();
            for _ in 0..2 {exact_carrier_header(r,key.as_ptr(),value.as_ptr());}
            for b in [b"first".as_slice(),b"\xff\0",b""] {
                exact_carrier_body(r,b.as_ptr(),b.len());
                println!("{:?}",&*r.cast::<Reply>());
            }
            drop(Box::from_raw(r.cast::<Reply>()));
        }
        for n in [(1<<20)-1,1<<20,(1<<20)+1] {
            let input:Vec<_>=(0..n).map(|i|i as u8).collect();
            let r=exact_carrier_response(206);
            exact_carrier_body(r,input.as_ptr(),input.len());
            let Reply::Response{body,..}=*Box::from_raw(r.cast::<Reply>()) else {panic!()};
            println!("window {n} {}",body==input);
        }
        exact_carrier_free_bytes(std::ptr::null_mut(),0);
        let mut reg=ArchiveRegistry::default();
        let ptr=(&mut reg as *mut ArchiveRegistry).cast();
        requests::exact_links_requests(ptr);
        requests_account::exact_links_requests_account(ptr);
        transport::select(ptr);
        println!("{}",reg.transport);
    }
}
