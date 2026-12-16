#[allow(dead_code,unused_imports)]
mod retained { include!(env!("ANDROID_LIMITED")); }
fn main(){
    let mut s=retained::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(!s.retain(0,&[17;1025]).unwrap());
    assert_eq!(s.length(0).unwrap(),0);
    assert!(!s.copy(0,&mut []).unwrap());
    assert!(s.retain(0,&[42;1024]).unwrap());
    let mut dst=[0;1024];
    assert!(s.copy(0,&mut dst).unwrap());
    assert_eq!(dst,[42;1024]);
    println!("owner refusal and retry passed");
}
