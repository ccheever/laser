// The Contract owner lends an expression tree and the schema vocabulary.
// Project its branches in preorder for the upstream cl_images_check_value.
pub(crate) fn check_value(
    prop: PropId,
    allowed: &[&str],
    value: &Expr,
    span: Span,
) -> Result<(), LowerError> {
    let mut expr = Vec::new();
    let mut pending = vec![value];
    while let Some(node) = pending.pop() {
        match node {
            Expr::Str(s, _) => {
                expr.push(0);
                expr.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                expr.extend(s.as_bytes());
            }
            Expr::Ternary(_, yes, no, _)
            | Expr::Match {
                some: yes,
                none: no,
                ..
            } => {
                expr.push(if matches!(node, Expr::Ternary(..)) {
                    1
                } else {
                    2
                });
                pending.push(no);
                pending.push(yes);
            }
            Expr::Typed(e, _, _) => {
                expr.push(3);
                pending.push(e);
            }
            Expr::Let { body, .. } => {
                expr.push(4);
                pending.push(body);
            }
            _ => expr.push(5),
        }
    }
    let mut words = Vec::new();
    let mut ends = Vec::new();
    for word in allowed {
        words.extend(word.as_bytes());
        ends.push(u32::try_from(words.len()).unwrap());
    }
    let mut msg = vec![0; prop.name().len() + words.len() + ends.len() * 2 + 80];
    let len = crate::image_plan::cl_images_check_value(
        prop.name().as_bytes(),
        &words,
        &ends,
        &expr,
        &mut msg,
    )
    .unwrap();
    if let Some(path) = std::env::var_os("IMAGE_TRACE") {
        use std::io::Write;
        let line = format!("{}\thint\n", std::thread::current().name().unwrap_or("-"));
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
    }
    if len == 0 {
        return Ok(());
    }
    err(
        "lower-attr-value",
        std::str::from_utf8(&msg[..len as usize])
            .unwrap()
            .to_owned(),
        span,
    )
}
