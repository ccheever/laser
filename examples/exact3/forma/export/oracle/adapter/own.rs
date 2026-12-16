/// Return a digest when the current design has a bounded DTCG export.
pub fn own_digest(current:&str,vocab:&Vocab)->Result<Option<String>,Vec<Diagnostic>>{
    let checked=crate::check(current,vocab);
    let _work=crate::budget::Work::begin(crate::budget::REIMPORT);
    let exported=checked.as_ref().ok().map(|f|crate::export::dtcg(f,vocab));
    let errors=exported.as_ref().and_then(|r|r.as_ref().err()).map(|ds|ds.iter().map(|d|d.message.as_str()).collect::<Vec<_>>().join("\0")).unwrap_or_default();
    match laser_forma::forma_export_own_digest(checked.is_ok(),matches!(exported,Some(Ok(_))),errors.as_bytes()).unwrap(){
        0=>Ok(None),
        1=>Ok(crate::export::digest(&exported.unwrap().unwrap())),
        2=>Err(exported.unwrap().unwrap_err()),
        _=>unreachable!()
    }
}
