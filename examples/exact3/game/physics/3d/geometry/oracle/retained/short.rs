#[path="abi/p3bank.rs"] mod bank;
fn main(){
    let mut s=bank::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(!s.load(0,&[0,0,3]).unwrap());
    assert!(!s.matches(0,&[]).unwrap());
    assert_eq!(s.read(0,0,0,&mut [0;3]).unwrap(),0);
}
