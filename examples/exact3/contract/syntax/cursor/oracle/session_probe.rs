
/// Expose only original parser entry points and return observable values.
pub fn session_probe(src: &str, attr: &str, source: u32) -> (String, String, String) {
    let rewritten = shorten_optional_types(src.to_owned());
    let (tokens, _) = Lexer::tokenize_recovering(attr, Span::at(1,1,1,source));
    let end = attribute_value_end(&tokens, 0);
    let (result, changes) = migration::parsed_with_edits_mode(src, source, false);
    let edits = changes.into_iter().map(crate::migrate::unpack).collect::<Vec<_>>();
    (rewritten, format!("{end:?}"), format!("{result:?} {edits:?}"))
}
