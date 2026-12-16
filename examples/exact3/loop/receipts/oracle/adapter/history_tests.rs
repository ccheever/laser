#[test]
fn history_contract() {
    let diff = ":100644 100644 a b M\0z\0:000000 100755 c d A\0x\0";
    let mut rows = Vec::new();
    project(diff, "\0abc\0\nz\0x\0", &mut rows).unwrap();
    assert_eq!(rows.len(), 14);
    assert_eq!(rows[6], 2);
    assert_eq!(rows[13], 1);
    assert_eq!(rows[1], u64::MAX);
    assert_eq!(project("missing", "", &mut rows).unwrap_err(), "missing changed input path");
    assert_eq!(diagnostic(0, "file"), "cause not found: file");
    let mut state=[0;17];
    let mut cmd=[0;256];
    let mut reply=[0;6];
    let input=[0;32];
    assert_eq!(ffi::lo_receipts_step(0,4,&input,&mut state,&mut cmd,&reply).unwrap(),20);
    assert!(cmd.starts_with(b"git\0diff-tree\0"));
    for phase in 1..=2 {
        reply[0]=phase;
        reply[4]=1;
        let op=ffi::lo_receipts_step(1,4,&input,&mut state,&mut cmd,&reply).unwrap();
        if phase==1 {
            assert_eq!(op,20);
            assert!(cmd.starts_with(b"git\0log\0"));
        } else {
            assert_eq!(op,0);
            assert_eq!(state[11],0);
        }
    }
    let mut indices=[9;2];
    let mut charge=[0];
    assert_eq!(ffi::lo_receipts_causes(&[0,0,1,0],b"a",&mut indices,&mut charge).unwrap(),1);
    assert_eq!((indices[0],charge[0]),(1,4));
}
