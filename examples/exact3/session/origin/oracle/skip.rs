include!("skip_bindings.rs");
fn main() {
    assert_eq!(ses_origin_observe(&mut [17]).unwrap(),17);
    assert!(ses_origin_drained(0,0,0,false).unwrap());
    assert_eq!(ses_origin_observed(false,false).unwrap(),1);
    assert_eq!(ses_origin_directory(0,0,true,b"/").unwrap(),30);
    assert_eq!(ses_origin_wait(false).unwrap(),10000);
    assert!(ses_origin_admit(true,39,26).unwrap());
    assert!(ses_origin_release(8).unwrap());
    assert_eq!(ses_origin_prepare(2,true).unwrap(),3);
    assert_eq!(ses_origin_start(true,true).unwrap(),2);
    assert!(ses_origin_root(false,true,b"/root",b"/root/a").unwrap());
    let mut q=ses_origin_launch(1,1,true,true).unwrap();
    assert_eq!(q.op,1);
    assert!(ses_origin_pump(&mut q,&SesCompletion{session:1,epoch:1,serial:1,resource:1,..Default::default()}).unwrap());
    assert_eq!(q.op,2);
    assert_eq!(ses_origin_end(1,3).unwrap(),1000);
    assert_eq!(ses_origin_field(b"range").unwrap(),2);
    assert_eq!(ses_origin_host(1,b"set_style",3,&[0,2,0,1,1,0,0,0],0).unwrap(),21);
    let mut dst=[0;128];
    assert_eq!(ses_origin_manifest(br#"{"app":{"id":"a"}}"#,&mut [0],&mut dst).unwrap(),1);
    assert_eq!(dst[0],b'a');
    assert_eq!(ses_origin_identity(b"a",b"b").unwrap(),2);
    assert_eq!(ses_origin_path(b"/a/../",&mut dst).unwrap(),5);
    assert_eq!(ses_origin_parent(b"/a/..").unwrap(),2);
    assert!(ses_origin_error(b"",19,0,&mut dst).unwrap()>0);
    let n=ses_origin_message(24,b"",b"",b"",b"",b"",b"",&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],b"an app with an origin collection does not reload in place yet; restart the session");
}
