#![allow(unused_imports,dead_code)]
include!(concat!(env!("W"),"/abi/catalogue.rs"));

pub fn encode(parts:&[impl AsRef<str>])->(Vec<u8>,Vec<u32>){
    let mut data=Vec::new();
    let ends=parts.iter().map(|s|{
        data.extend_from_slice(s.as_ref().as_bytes());
        u32::try_from(data.len()).unwrap()
    }).collect();
    (data,ends)
}
pub fn write(mut call:impl FnMut(&mut [u8])->Result<i64,LaserError>)->String{
    let mut bytes=vec![0;512];
    let mut n=call(&mut bytes).unwrap();
    if n<0 {
        bytes.resize(usize::try_from(-n).unwrap(),0);
        n=call(&mut bytes).unwrap();
        assert_eq!(n as usize,bytes.len());
    }
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}
pub fn argv(s:String)->Vec<String>{
    if s.is_empty(){return vec![]}
    s.split('\0').map(str::to_owned).collect()
}
pub fn reason(code:u32)->Option<&'static str>{
    if code==0{return None}
    Some(["compiler wrapper","compiler outside the toolchain or SDK","linker outside the toolchain or SDK",
        "external ICU data directory","external Cargo build directory","response file flags","profile-guided flags","unreadable Cargo configuration","Cargo configuration adds files or environment",
        "Cargo configuration overrides dependency paths","release configuration may change Cargo metadata"][code as usize-1])
}
pub fn config(data:&[u8], mode:u32)->u32 {
    let mut words=vec![0;16*(data.len()+2)];
    let code=at_catalogue_config(data,mode,&mut words,&mut vec![0;data.len()]).unwrap();
    assert_ne!(code,12,"insufficient TOML event space");
    code
}
