// The K lengths include the separator and reserve u32::MAX for refusal.
// Copy arbitrarily long prefixes in bounded loans. The temporary trailing
// separator on a prefix is overwritten by the next chunk.
const NAME_PART:usize=65536;
fn prefix(dst:&mut Vec<u8>, bytes:&[u8]){
    for part in bytes.chunks(NAME_PART){
        let start=dst.len();
        dst.resize(start+part.len()+1,0);
        let n=inline_ffi::cs_hoisted(&[],part,&mut dst[start..]).unwrap();
        assert_eq!(usize::try_from(n).unwrap(),part.len()+1);
        dst.pop();
    }
}
pub(crate) fn lifted_name(name:&str,n:u32)->String{
    let mut dst=Vec::with_capacity(name.len().checked_add(11).unwrap());
    let split=name.len().saturating_sub(NAME_PART);
    prefix(&mut dst,&name.as_bytes()[..split]);
    dst.resize(name.len()+11,0);
    let size=inline_ffi::cs_lifted(&name.as_bytes()[split..],n,&mut dst[split..]).unwrap();
    assert_ne!(size,u32::MAX);
    dst.truncate(split+usize::try_from(size).unwrap());
    String::from_utf8(dst).unwrap()
}
pub(crate) fn hoisted_name(component:&str,name:&str)->String{
    let len=name.len().checked_add(component.len()).unwrap().checked_add(1).unwrap();
    let mut dst=Vec::with_capacity(len);
    let split=name.len().saturating_sub(NAME_PART);
    prefix(&mut dst,&name.as_bytes()[..split]);
    let end=component.len().min(NAME_PART);
    dst.resize(name.len()+1+end,0);
    let size=inline_ffi::cs_hoisted(&component.as_bytes()[..end],&name.as_bytes()[split..],&mut dst[split..]).unwrap();
    assert_ne!(size,u32::MAX);
    dst.truncate(split+usize::try_from(size).unwrap());
    prefix(&mut dst,&component.as_bytes()[end..]);
    String::from_utf8(dst).unwrap()
}
