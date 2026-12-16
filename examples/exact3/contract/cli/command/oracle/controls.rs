// Each probe checks observables, including writes, so an early adapter
// return is distinguishable even when the successful status is zero.
fn main() {
    let mut job=[0;10];
    let mut bytes=[0;512];
    let mut err=[0;256];
    let mut size=[0];
    let action=k_dispatch::cli_main(b"build\0a\0",&mut job).unwrap();
    assert!(action==0 && job[8]==1 && job[9]==6,"cli_main");
    let n=k_usage::cli_command_usage(3,1,&mut bytes).unwrap();
    assert!(n>0 && bytes.starts_with(b"usage: contract preflight "),"cli_command_usage");
    assert_eq!(k_usage::cli_command_stdout(0).unwrap(),-1,"cli_command_stdout");
    let status=k_build_flow::cli_build_step(b"a\0",1,1,&[],&mut job).unwrap();
    assert!(status==0 && job[3]==32,"cli_build_step");
    let n=k_verify::cli_verify_run(b"a\0",b"/sdk",b"",b"",b"",false,
        17,3,&[],&mut job,&mut bytes).unwrap();
    assert!(n==1 && bytes[0]==b'a' && job[3]==21,"cli_verify_run");
    let n=k_ts::cli_command_ts_build(3,b"494243300200",&mut bytes,&mut err,&mut size).unwrap();
    assert!(n==6 && bytes.starts_with(b"IBC0\x02\x00"),"cli_command_ts_build");
    let n=k_ts_path::cli_command_ts_path(b"d",b"",b"",b"",false,false,false,&mut bytes).unwrap();
    assert!(n==20 && bytes.starts_with(b"d/bin/exact-ts-build"),"cli_command_ts_path");
    let n=k_ts_request::cli_command_ts_request(b".",b"",b"",b"x",&[1],&[],false,false,false,&mut bytes).unwrap();
    assert!(n>0 && bytes[..n as usize].ends_with(b"[\x22x\x22]}"),"cli_command_ts_request");
    let payload=k_ts::CliBuiltTs{bundle:2,manifest:1,bytecode:0};
    let n=k_ts::cli_command_ts_publish(payload,&[],u32::MAX,&mut job).unwrap();
    assert!(n==3 && job[..3]==[2,1,0],"cli_command_ts_publish");
    let n=k_ts_reply::cli_command_ts_reply(br#"{"Ok":["a","b"]}"#,&mut bytes,&mut job).unwrap();
    assert!(n==2 && job[..2]==[1,2] && bytes.starts_with(b"ab"),"cli_command_ts_reply");
    let n=k_build_flow::cli_build_report(b"{}\0",b"[]\0",false,&mut bytes).unwrap();
    assert!(n==8 && bytes.starts_with(b"[{},[]]\n"),"cli_build_report");
}
