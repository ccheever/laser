fn write_css(mut f: impl FnMut(&mut [u8]) -> i64) -> Option<Box<str>> {
    let mut dst = vec![0; 128];
    let mut n = f(&mut dst);
    if n < -1 {
        dst.resize((-2 - n).try_into().unwrap(), 0);
        n = f(&mut dst);
    }
    dst.truncate(n.try_into().ok()?);
    Some(String::from_utf8(dst).unwrap().into_boxed_str())
}
