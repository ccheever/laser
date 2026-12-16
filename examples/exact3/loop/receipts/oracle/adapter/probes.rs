#[test]
fn projection_contract() {
    assert_eq!(cargo_packages("cargo test -p x"),["x"]);
    assert!(partial("Cargo.toml"));
    let mut u=Unit::default();
    u.paths.push("a".into());
    assert!(declares_timing_input(&u,"a"));
    let rows=vec![("x".into(),toml::from_str("check=''").unwrap())];
    assert_eq!(Units::declaration_rows(&u,&rows).count(),1);
    let mut flags=[0];
    let mut map=[0;4];
    let catalog=[1,0,0,0,0];
    let entry=[10,0,0,1,0,u64::MAX,0];
    assert_eq!(ffi::lo_receipts_changed_readers(&catalog,&entry,b"Cargo.lock",&mut flags,&mut map).unwrap(),4);
    assert_eq!(map,[1,1,10,1]);
    assert_eq!(ffi::lo_receipts_projection(b"Cargo.toml",false,false,false).unwrap(),3);
    assert!(ffi::lo_receipts_setting(b"global").unwrap());
    assert_eq!(ffi::lo_receipts_control(b"Cargo.lock",b"x",false).unwrap(),2);
    assert_eq!(ffi::lo_receipts_classify(b".cargo/config",false).unwrap(),1);
    let mut listing=[0;5];
    assert_eq!(ffi::lo_receipts_listing(0,0,b"100644 blob x\ta\0",&mut listing).unwrap(),1);
    let mut spans=[0;3];
    let mut scratch=[0;128];
    let mut dst=[0;100];
    let count=ffi::lo_receipts_parts(b"u",&[1,1,1,1,1,u64::MAX,u64::MAX,u64::MAX,1],b"a",&mut scratch,&mut spans,&mut dst).unwrap();
    let pair=format!("{:?}",["a","a"]);
    assert_eq!(&dst[..count as usize],format!("a{:?}",[Some(&pair),Some(&pair)]).as_bytes());
}
