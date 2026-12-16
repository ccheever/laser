#[allow(dead_code,unused_imports)]
mod retained { include!(env!("ANDROID_OWNER")); }
fn main() {
    let mut s=retained::host::Session::new(2).unwrap();
    assert!(s.copy(0,&mut []).is_err());
    s.create(0).unwrap();
    s.create(1).unwrap();
    assert!(s.create(0).is_err());
    assert!(!s.copy(0,&mut []).unwrap());
    assert!(s.retain(0,&[]).unwrap());
    assert!(!s.retain(0,b"replace").unwrap());
    assert!(s.copy(0,&mut []).unwrap());
    let data:Vec<_>=(0..16385).map(|i|(i*31) as u8).collect();
    assert!(s.retain(1,&data).unwrap());
    assert_eq!(s.length(1).unwrap() as usize,data.len());
    assert_eq!(s.length(0).unwrap(),0);
    let mut short=[123;3];
    assert!(!s.copy(1,&mut short).unwrap());
    assert_eq!(short,[123;3]);
    let mut dst=vec![0;data.len()];
    assert!(s.copy(1,&mut dst).unwrap());
    assert_eq!(dst,data);
    s.destroy(1).unwrap();
    assert!(s.length(1).is_err());
    s.create(1).unwrap();
    assert_eq!(s.length(1).unwrap(),0);
    s.restart();
    assert!(s.length(0).is_err());
    println!("owner lifecycle passed");
}
