pub(crate) fn format_value(value: &Value) -> String {
    let a=prefix(value);
    let mut stack=vec![0;2*a.len()];
    let mut dst = vec![0; 128];
    loop {
        let n=cli_k::cli_format_value(&a,&mut stack,&mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
