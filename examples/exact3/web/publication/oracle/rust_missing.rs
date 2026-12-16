// Deliberate negative control. Keep the K call live, discard its result
// and supply Rust's own entry body in the scratch adapter.
pub fn missing(files: &Files, lang: &str, edit_only: bool, embedded: bool) -> Files {
    let _discard = forwarded_missing(files, lang, edit_only, embedded);
    let mut result = files.clone();
    if !edit_only && !embedded {
        result.entry("404.html".into()).or_insert_with(|| {
            let mut page = crate::projection::Page::default();
            page.html.push_str("<h1>Not found</h1>");
            (crate::output::open_document("Not found",lang,&page,("",""),"",false)
                + crate::output::DOCUMENT_END).into_bytes()
        });
    }
    result
}
