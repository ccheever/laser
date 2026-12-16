#![allow(unused_imports)]
include!(env!("SCHEMA_ABI"));
fn main() {
    let mut s = host::Session::new(2).unwrap();
    let missing = u64::MAX;
    let bound = 1_u64 << 32;
    for n in 0..2 { s.create(n).unwrap(); }
    assert!(!s.gs_schema_member(0,9,0).unwrap());
    assert_eq!(s.gs_schema_base(0,0,0,false).unwrap(),missing);
    assert!(s.gs_schema_list(0,7,2).unwrap());
    assert!(!s.gs_schema_list(0,9,0).unwrap());
    assert!(!s.gs_schema_member(0,8,2).unwrap());
    assert!(s.gs_schema_member(0,9,0).unwrap());
    assert_eq!(s.gs_schema_base(0,7,0,false).unwrap(),missing);
    assert!(s.gs_schema_member(0,10,1).unwrap());
    assert!(!s.gs_schema_list(0,8,u32::MAX).unwrap());
    assert!(s.gs_schema_list(0,9,0).unwrap());
    assert_eq!(s.gs_schema_base(0,9,0,false).unwrap(),2);
    assert!(s.gs_schema_list(0,7,1).unwrap());
    assert!(s.gs_schema_member(0,33,1).unwrap());
    assert!(s.gs_schema_list(0,8,2).unwrap());
    assert!(s.gs_schema_member(0,9,0).unwrap());
    assert!(s.gs_schema_member(0,44,0).unwrap());
    assert_eq!(s.gs_schema_base(0,7,1,false).unwrap(),bound+1);
    assert_eq!(s.gs_schema_base(0,7,u32::MAX,false).unwrap(),0);
    assert_eq!(s.gs_schema_base(0,8,0,false).unwrap(),3);
    assert_eq!(s.gs_schema_base(0,8,1,false).unwrap(),bound+4);
    assert_eq!(s.gs_schema_base(0,8,u32::MAX,false).unwrap(),3);
    assert_eq!(s.gs_schema_base(1,7,1,false).unwrap(),missing);
    assert!(s.gs_schema_list(1,7,1).unwrap());
    assert!(s.gs_schema_member(1,9,1).unwrap());
    assert_eq!(s.gs_schema_base(0,7,0,false).unwrap(),bound);
    assert_eq!(s.gs_schema_base(0,7,2,false).unwrap(),0);
    assert_eq!(s.gs_schema_base(0,7,4,false).unwrap(),0);
    assert_eq!(s.gs_schema_base(0,9,2,false).unwrap(),2);
    assert!(s.gs_schema_list(1,8,u32::MAX-1).unwrap());

    // The last number is the binding diagnostic, or zero for publication.
    let edge = |s: &mut host::Session, a, b, refs, rows, drefs, drows| {
        s.gs_schema_bind(0, a,b,4,4,4,4,true,refs,rows,drefs,drows).unwrap()
    };
    assert_eq!(s.gs_schema_edge(0,5).unwrap(),missing);
    assert_eq!(s.gs_schema_edge(0,u32::MAX).unwrap(),missing);
    assert_eq!(edge(&mut s,5,0,1,0,1,0),11);
    assert_eq!(edge(&mut s,0,5,1,0,1,0),11);
    assert_eq!(edge(&mut s,0,0,1,0,1,0),1);
    assert_eq!(s.gs_schema_bind(0,0,1,4,8,4,4,true,1,0,1,0).unwrap(),2);
    assert_eq!(s.gs_schema_bind(0,0,1,4,4,4,4,false,1,0,1,0).unwrap(),3);
    for (r,n,t,m,code) in [(2,0,1,0,7),(1,1,1,0,8),(1,0,2,0,9),(1,0,1,1,10)] {
        assert_eq!(edge(&mut s,0,1,r,n,t,m),code);
        assert_eq!(s.gs_schema_edge(0,1).unwrap(),missing);
    }
    assert_eq!(edge(&mut s,0,1,1,0,1,0),0);
    assert_eq!(edge(&mut s,0,1,2,1,2,1),6);
    assert_eq!(edge(&mut s,1,2,1,0,1,0),4);
    assert_eq!(edge(&mut s,2,0,1,0,1,0),4);
    assert_eq!(edge(&mut s,2,1,1,0,1,0),5);
    assert_eq!(edge(&mut s,0,4,1,0,1,0),0);
    assert_eq!(edge(&mut s,3,2,1,0,1,0),0);
    assert_eq!(s.gs_schema_edge(1,0).unwrap(),missing);
    for (slot, expected) in [missing,0,3,missing,0].into_iter().enumerate() {
        assert_eq!(s.gs_schema_edge(0,slot as u32).unwrap(),expected);
    }
    assert_eq!(s.gs_schema_base(0,8,u32::MAX,true).unwrap(),bound+2);
    assert_eq!(s.gs_schema_base(0,8,u32::MAX-3,true).unwrap(),3);
    assert_eq!(s.gs_schema_base(0,7,1,true).unwrap(),bound+1);
    assert!(s.gs_schema_list(0,88,2).unwrap());
    assert_eq!(edge(&mut s,0,1,1,0,1,0),11);
    for n in 0..2 { s.destroy(n).unwrap(); }
}
