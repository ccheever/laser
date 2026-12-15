#[path="kept/readings.rs"] mod readings;
fn main(){
    let data=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut src=&data[..];
    let mut count=0;
    while !src.is_empty(){
        let n=u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
        let name=std::str::from_utf8(&src[4..4+n]).unwrap();
        src=&src[4+n..];
        let ms=f64::from_le_bytes(src[..8].try_into().unwrap());
        let s=if src[8]!=0 {readings::header().to_owned()}else{readings::beside(name,ms)};
        let size=u32::from_le_bytes(src[12..16].try_into().unwrap()) as usize;
        assert_eq!(s.as_bytes(),&src[16..16+size]);
        src=&src[16+size..];
        count+=1;
    }
    assert_eq!(count,72);
    println!("{count} formatted lines matched");
}
