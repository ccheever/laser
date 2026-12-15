fn response(kind: u32, ok: bool, digest: u64, a: &str, b: &str, ds: &str) -> String {
    let mut dst = vec![0;128 + (a.len()+b.len())*if kind==9 {6} else {1} + ds.len()];
    let n=st_k::st_response(kind,ok,digest,a.as_bytes(),b.as_bytes(),ds.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
pub(crate) fn no(code: &str, message: &str, refused: &[Diagnostic]) -> String {
    response(9,false,0,code,message,&diagnostics(refused))
}
