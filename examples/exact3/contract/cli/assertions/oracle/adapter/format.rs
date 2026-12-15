fn rendered(lhs: &Value, rhs: Option<&Value>, format: bool) -> String {
    let a = prefix(lhs);
    let b = rhs.map(prefix).unwrap_or_default();
    let mut stack = vec![0; 2 * a.len().max(b.len())];
    let mut dst = vec![0; 128];
    loop {
        let n = if format {
            cli_k::cli_format_value(&a, &mut stack, &mut dst)
        } else {
            cli_k::cli_eval_asserts(&a, &b, &mut stack, &mut dst)
        }.unwrap();
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

pub(crate) fn format_value(value: &Value) -> String {
    rendered(value, None, true)
}
