include!("frames.rs");
include!(concat!(env!("AT_WORK"),"/traced.rs"));
pub(super) fn write(mut f: impl FnMut(&mut [u8])->Result<i64,ffi::LaserError>) -> Result<Vec<u8>,String> {
    let mut bytes=Vec::new();
    let required=f(&mut bytes).map_err(|e|format!("{e:?}"))?;
    if required==0 {return Ok(bytes);}
    let size=required.checked_neg().and_then(|n|u32::try_from(n).ok())
        .ok_or("invalid K output request")?;
    bytes.try_reserve_exact(size as usize).map_err(|e|e.to_string())?;
    bytes.resize(size as usize,0);
    let n=f(&mut bytes).map_err(|e|format!("{e:?}"))?;
    if n!=size as i64{return Err("K output length changed".into());}
    Ok(bytes)
}
// Infallible Rust interfaces take validated schema or command arguments.
pub(super) fn validated(f:impl FnMut(&mut [u8])->Result<i64,ffi::LaserError>)->Vec<u8>{
    write(f).expect("validated K argument")
}
pub(super) fn text(f: impl FnMut(&mut [u8])->Result<i64,ffi::LaserError>)->String {
    String::from_utf8(validated(f)).unwrap()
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
