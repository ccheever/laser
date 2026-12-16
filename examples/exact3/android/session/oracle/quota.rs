#[allow(dead_code,unused_imports)]
mod packet {include!(env!("ANDROID_QUOTA"));}
fn main(){
    let mut s=packet::host::Session::new(2).unwrap();
    for i in 0..2 {s.create(i).unwrap();}
    let mut count=0;
    while s.append(0,b"a",false).unwrap(){count+=1;assert!(count<=1024);}
    assert!(count>0);
    assert!(!s.append(0,b"rollback",false).unwrap());
    assert_eq!(s.stored(0).unwrap(),count);
    assert!(!s.append(1,&[7;2049],true).unwrap());
    assert_eq!(s.stored(1).unwrap(),0);
    assert!(s.append(1,&[8;2048],false).unwrap());
    let mut dst=[0;2048];
    assert!(s.receive(1,&mut dst).unwrap());
    assert_eq!(dst,[8;2048]);
}
