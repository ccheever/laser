// Exercise every generated trace entry, including host-specific calls
// on machines where the corresponding original test is not compiled.
mod k {include!("trace_bindings.rs");}
fn main() {
    let mut dst=[0;512];
    let mut words=[0;64];
    let mut small=[0;8];
    let mut scratch=[0;512];
    let mut flags=[0;1];
    let source=br#"[{"id":"a","command":"true","writes":[]}]"#;
    assert_eq!(k::lo_trace_message(0,b"a",&mut dst).unwrap(),36);
    assert_eq!(k::lo_trace_parse(source,&mut words,&mut scratch,&mut dst).unwrap(),1);
    assert_eq!(k::lo_trace_recording(&words,&scratch,&mut dst,&mut [0;64]).unwrap(),64);
    assert_eq!(k::lo_trace_recorded_for(&words,&scratch,b"x",1,u64::MAX,&mut dst).unwrap(),0);
    let size=k::lo_trace_pretty(&words,&scratch,&mut dst).unwrap();
    assert_eq!(size,b"  {\n    \"id\": \"a\",\n    \"command\": \"true\",\n    \"writes\": []\n  }".len() as u32);
    assert_eq!(k::lo_trace_audit_read(0,&[1],b"x",false,true,0,&mut words).unwrap(),0);
    assert_eq!(k::lo_trace_frame(0,0,&mut dst).unwrap(),3);
    assert_eq!(k::lo_trace_directory(0,0,&mut small).unwrap(),1);
    assert!(k::lo_trace_mac(1,1).unwrap());
    assert_eq!(k::lo_trace_identities(b"true",b"",false,false,false,&mut dst,&mut small).unwrap(),4);
    assert!(k::lo_trace_refusals(&[],b"",0,0,b"",false,&mut words,&mut dst).unwrap());
    assert!(k::lo_trace_coverage(b"", &[],&[],&[],&[],&mut small).unwrap());
    assert_eq!(k::lo_trace_request(b"a",&[1],&[1],&[1],&[1],&[0],&mut small,&mut dst).unwrap(),0);
    assert!(k::lo_trace_needed(&[0],&[0],&[],&mut flags).unwrap());
    assert_eq!(k::lo_trace_snapshot(false,b"target/file",b"a",&mut dst).unwrap(),11);
    assert_eq!(k::lo_trace_delta(b"", &[],0,&mut words).unwrap(),0);
    assert!(k::lo_trace_events(b"boot a\n",false,0,&mut words).unwrap());
    assert_eq!(k::lo_trace_outcome(b"passed",true,true,false,b"a",&[],1,&mut small,&mut dst).unwrap(),0);
    assert_eq!(k::lo_trace_unchanged(false,false,b"",b"",&mut dst).unwrap(),0);
    assert_eq!(k::lo_trace_step(0,3,b"",&mut words,&mut dst,&[]).unwrap(),2);
}
