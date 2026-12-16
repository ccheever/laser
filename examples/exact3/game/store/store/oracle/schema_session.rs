#![allow(unused_imports)]
include!(env!("SCHEMA_ABI"));
fn main() {
    let mut s = host::Session::new(2).unwrap();
    let missing = u64::MAX;
    let bound = 1_u64 << 32;
    for n in 0..2 { s.create(n).unwrap(); }
    assert!(!s.gs_schema_member(0,9,0).unwrap());
    assert_eq!(s.gs_schema_base(0,0,0).unwrap(),missing);
    assert!(s.gs_schema_list(0,7,2).unwrap());
    assert!(!s.gs_schema_list(0,9,0).unwrap());
    assert!(!s.gs_schema_member(0,8,2).unwrap());
    assert!(s.gs_schema_member(0,9,0).unwrap());
    assert_eq!(s.gs_schema_base(0,7,0).unwrap(),missing);
    assert!(s.gs_schema_member(0,10,1).unwrap());
    assert!(!s.gs_schema_list(0,8,u32::MAX).unwrap());
    assert!(s.gs_schema_list(0,9,0).unwrap());
    assert_eq!(s.gs_schema_base(0,9,0).unwrap(),2);
    assert!(s.gs_schema_list(0,7,1).unwrap());
    assert!(s.gs_schema_member(0,33,1).unwrap());
    assert!(s.gs_schema_list(0,8,2).unwrap());
    assert!(s.gs_schema_member(0,9,0).unwrap());
    assert!(s.gs_schema_member(0,44,0).unwrap());
    assert_eq!(s.gs_schema_base(0,7,1).unwrap(),bound+1);
    assert_eq!(s.gs_schema_base(0,7,u32::MAX).unwrap(),0);
    assert_eq!(s.gs_schema_base(0,8,0).unwrap(),3);
    assert_eq!(s.gs_schema_base(0,8,1).unwrap(),bound+4);
    assert_eq!(s.gs_schema_base(0,8,u32::MAX).unwrap(),3);
    assert_eq!(s.gs_schema_base(1,7,1).unwrap(),missing);
    assert!(s.gs_schema_list(1,7,1).unwrap());
    assert!(s.gs_schema_member(1,9,1).unwrap());
    assert_eq!(s.gs_schema_base(0,7,0).unwrap(),bound);
    assert_eq!(s.gs_schema_base(0,7,2).unwrap(),0);
    assert_eq!(s.gs_schema_base(0,7,4).unwrap(),0);
    assert_eq!(s.gs_schema_base(0,9,2).unwrap(),2);
    assert!(s.gs_schema_list(1,8,u32::MAX-1).unwrap());
    for n in 0..2 { s.destroy(n).unwrap(); }
}
