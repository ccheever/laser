pub(crate) fn format_value(value: &Value) -> String {
    let a=prefix(value);
    let mut stack=vec![0;(2*a.len()).min(u32::MAX as usize)];
    let mut dst = vec![0; 128];
    loop {
        let n=cli_k::cli_format_value(&a,&mut stack,&mut dst).unwrap();
        if n == -1 {
            dst.resize(crate::vnext::grow_loan(dst.len(),0), 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
