fn refusal(code: u32, s: &[u8], extra: &[u8]) -> String {
    let mut d = vec![0; s.len() + extra.len() + 128];
    let n = ast::ast_refusal(code, s, extra, &mut d).unwrap() as usize;
    if n > d.len() {
        d.resize(n, 0);
        assert_eq!(
            ast::ast_refusal(code, s, extra, &mut d).unwrap() as usize,
            n
        );
    }
    d.truncate(n);
    String::from_utf8(d).unwrap()
}
pub fn clipboard_writer(p: &exact_plan::Plan, value: &serde_json::Value) -> Result<bool, String> {
    let mut counts = Vec::new();
    let required = exact_core_plan::clipboard_writer_required(p);
    exact_core_plan::any_command(p, |name, argc| {
        if exact_core_plan::clipboard_command(p, name) {
            counts.push(u32::try_from(argc).unwrap_or(u32::MAX));
        }
        false
    });
    let bytes = serde_json::to_vec(value).unwrap();
    match ast::ast_clipboard(required, &counts, &bytes).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err("copyText takes one text argument".into()),
        3 => Err("copyText(text) requires the clipboard.write grant in app.json".into()),
        _ => panic!("invalid serialized manifest"),
    }
}
