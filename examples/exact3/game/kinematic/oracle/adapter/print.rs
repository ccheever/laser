fn main(){
    use std::io::Write;
    let (script,world)=observe();
    let value=k::kin_script(2,script,world).unwrap();
    assert_eq!(value.request,3);
    let mut bytes=[0;19];
    let n=k::kin_print(value.argument,&mut bytes).unwrap();
    std::io::stdout().write_all(&bytes[..n as usize]).unwrap();
}
