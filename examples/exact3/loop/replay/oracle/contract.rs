// ABI entry controls for operations outside the two original test modules.
#[test]
fn lo_replay_boundary_contract() {
    assert_eq!(abi::lo_replay_resolve(false,false,true).unwrap(),3);
    let line=br#"{"command":"x","seconds":1,"build_seconds":0}"#;
    let mut dst=vec![0;line.len()];
    let mut row=[0;5];
    assert_eq!(abi::lo_replay_decode(line,&mut dst,&mut row,&mut [0;2]).unwrap(),0);
    assert_eq!(row[2],1f64.to_bits());
    assert_eq!(abi::lo_replay_priority(4,true,0,1000,0,false,0).unwrap(),1f64.to_bits());
    let c=Command{command:"x".into(),..Command::default()};
    assert_eq!(layout::row_directory(&c,None),crate::tree::digest([b"x".as_slice(),b"",b""]));
    assert_eq!(layout::early_target(12),crate::tree::digest([b"early-target".as_slice(),b"12"]));
    let mut pair=[0;7];
    assert_eq!(abi::lo_replay_project_rows(&[0,0,0,1,2,0],&mut pair).unwrap(),0);
    assert_eq!(pair,[0,1,1,0,0,2,2]);
    let mut growth=[0];
    assert_eq!(abi::lo_replay_overrun(2f64.to_bits(),2f64.to_bits(),1,&mut growth).unwrap(),2);
    assert_eq!(growth,[1]);
    let mut slots=[77];
    let mut ids=[99;4];
    assert_eq!(abi::lo_replay_targets(&[0,3,1,3],&[0,2,0,4],&mut ids,&mut slots).unwrap(),1);
    assert_eq!((ids[0],slots[0]),(2,2));
}
