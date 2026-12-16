include!("skip_bindings.rs");
macro_rules! probe {
    ($call:expr => $expected:expr) => { assert_eq!($call.unwrap(), $expected) }
}
fn main() {
    probe!(ses_origin_observe(&mut SesOriginObserver{action:5,slot:17}) => 17);
    probe!(ses_origin_drained(0,0,0,false) => true);
    probe!(ses_origin_observed(false,false,1) => SesOriginObserver{action:1,slot:0});
    probe!(ses_origin_bind(&mut SesOriginObserver{action:3,slot:17}) => SesOriginObserver{action:5,slot:17});
    probe!(ses_origin_ready(&mut SesOriginObserver{action:4,slot:0},true) => true);
    probe!(ses_origin_lookup(30,2,true,b"/") => 17);
    probe!(ses_origin_directory(&mut SesOriginWalk::default(),0,b"/",&mut [0]) => 30);
    probe!(ses_origin_wait(false) => std::time::Duration::from_secs(10).as_millis() as u64);
    probe!(ses_origin_admit(true,39,26) => true);
    probe!(ses_origin_release(8) => true);
    probe!(ses_origin_prepare(2,true) => 3);
    probe!(ses_origin_start(true,true) => 2);
    probe!(ses_origin_root(&mut SesTransportRoot::default(),&mut SesRootCheck::default(),false,1,b"/root",b"/root/a",true,true) => std::path::Path::new("/root/a").starts_with("/root") as u32);
    probe!(ses_origin_launch(1,1,true,true) => SesRequest{session:1,epoch:1,serial:1,op:1,resource:1,payload:1,capacity:0});
    let mut q=SesRequest{session:1,epoch:1,serial:1,op:1,resource:1,payload:1,capacity:0};
    probe!(ses_origin_pump(&mut q,&SesCompletion{session:1,epoch:1,serial:1,resource:1,..Default::default()}) => true);
    assert_eq!(q.op,2);
    probe!(ses_origin_end(1,3) => std::time::Duration::new(1,3).as_millis() as u64);
    probe!(ses_origin_record(1,b"set_token",3) => SesOriginHost{variant:20,..Default::default()});
    let mut row=SesOriginHost{variant:20,name:1,value:1,..Default::default()};
    probe!(ses_origin_field(&mut row,b"range",3,1) => true);
    probe!(ses_origin_range(&mut row,b"bounds",0,1) => true);
    probe!(ses_origin_host(&row) => 20);
    let mut dst=[0;128];
    probe!(ses_origin_manifest(br#"{"app":{"id":"a"}}"#,&mut [0],&mut dst) => 1);
    assert_eq!(dst[0],b'a');
    probe!(ses_origin_identity(b"a",b"b") => 2);
    probe!(ses_origin_read(1,b"",b"", &mut dst) => SesOriginRead{tag:1,count:0});
    probe!(ses_origin_path(b"/a/../",&mut dst) => std::path::Path::new("/a/../").components().collect::<std::path::PathBuf>().as_os_str().len() as i64);
    probe!(ses_origin_parent(b"/a/..") => std::path::Path::new("/a/..").parent().unwrap().as_os_str().len() as u32);
    probe!(ses_origin_page(&mut SesOriginPage::default(),&mut [0;135],b"",true,&mut dst) => 19);
    probe!(ses_origin_location(19,1,0,&mut dst) => "EOF while parsing a value at line 1 column 0".len() as i64);
    probe!(ses_origin_error(b"",19,0,&mut dst) => "EOF while parsing a value at line 1 column 0".len() as i64);
    probe!(ses_origin_message(24,b"",b"",b"",b"",b"",b"",&mut dst) => b"an app with an origin collection does not reload in place yet; restart the session".len() as u64);
}
