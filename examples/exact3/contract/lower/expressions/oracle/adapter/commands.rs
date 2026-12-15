pub fn command_args<'e>(name: &str, args: &'e [Expr]) -> Vec<Option<&'e Expr>> {
    let mut text = vec![];
    let mut rows = vec![];
    let mut refs = vec![];
    for arg in args {
        let i = u32::try_from(refs.len()).unwrap();
        refs.push(arg);
        if let Expr::NamedArg(key, value, _) = arg {
            refs.push(value.as_ref());
            rows.extend([i, i+1, u32::try_from(text.len()).unwrap(), u32::try_from(key.len()).unwrap()]);
            text.extend(key.as_bytes());
        } else {
            rows.extend([i, i, u32::MAX, 0]);
        }
    }
    let mut dst = vec![0; args.len()+6];
    let n = cl_ffi::cl_expr_command_args(name.as_bytes(), &text, &rows, &mut dst).unwrap();
    dst[..n as usize].iter().map(|&i| refs.get(i as usize).copied()).collect()
}
