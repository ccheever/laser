include!("frames.rs");
include!(concat!(env!("AT_WORK"),"/traced.rs"));
pub(super) fn write(mut f: impl FnMut(&mut [u8])->Result<i64,ffi::LaserError>) -> Vec<u8> {
    let mut bytes=Vec::new();
    let required=f(&mut bytes).unwrap();
    assert!(required<=0);
    if required<0 {
        bytes.resize(u32::try_from(-required).unwrap() as usize,0);
        assert_eq!(f(&mut bytes).unwrap(),-required);
    }
    bytes
}
pub(super) fn text(f: impl FnMut(&mut [u8])->Result<i64,ffi::LaserError>)->String {
    String::from_utf8(write(f)).unwrap()
}
pub(super) fn strings(mut bytes:&[u8])->Vec<String>{
    let mut result=vec![];
    while !bytes.is_empty(){
        let n=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        result.push(String::from_utf8(bytes[4..n+4].to_vec()).unwrap());
        bytes=&bytes[n+4..];
    }
    result
}
pub(super) fn take<'a>(s:&mut &'a [u8])->&'a [u8] {
    let n=u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
    let (v,rest)=s[4..].split_at(n);
    *s=rest;
    v
}
