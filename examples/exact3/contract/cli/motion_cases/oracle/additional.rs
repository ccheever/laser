pub fn format(s: &str) -> Result<String, contract_syntax::SyntaxError> {
    let r = contract_syntax::fmt::format(s);
    match &r {
        Ok(p) => observe(17, s, p.as_bytes(), ""),
        Err(e) => observe(17, s, &[], &e.id),
    }
    r
}
pub fn lean_path(p: &Path, name: &str) -> Result<String, CompileError> {
    let s = std::fs::read_to_string(p).unwrap();
    let r = contract::lean::lean_path(p,name);
    match &r {
        Ok(text) => observe(18, &s,text.as_bytes(), ""),
        Err(e) => observe(18, &s,&[], &e.id),
    }
    r
}
pub fn symbols_json(p: &Path,name: Option<&str>) -> Result<String,contract::PartialSymbols> {
    let s = std::fs::read_to_string(p).unwrap();
    let r = contract::symbols_json(p,name);
    match &r {
        Ok(text) => {
            let fixed=text.replace(p.to_str().unwrap(), "$FILE");
            observe(19, &s,fixed.as_bytes(), "")
        },
        Err(_) => panic!("symbols query failed"),
    }
    r
}
pub fn migrate(before: &str, path: &Path, out: &std::process::Output) {
    observe(20,before,&std::fs::read(path).unwrap(), if out.status.success() { "" } else { "refused" });
}
