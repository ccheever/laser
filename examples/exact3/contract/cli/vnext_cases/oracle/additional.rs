pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn cst_input(s:&str)->&str {observe(37,s,&[],"");s}
pub fn query(q:&str)->&str {println!("query\t{}",hex(q));q}
pub fn why_path_json(p:&Path,q:&str,stdin:Option<&str>)->serde_json::Value {
    let v=contract::why_path_json(p,query(q),stdin);
    let s=stdin.map(str::to_owned).unwrap_or_else(||std::fs::read_to_string(p).unwrap());
    record_json(38,&s,&v);
    v
}
fn record_json(op:u8,s:&str,v:&serde_json::Value) {
    let text=v.to_string().replace(env!("CARGO_MANIFEST_DIR"),"$CLI")
        .replace("\"file\":\"with_previews.contract\"", "\"file\":\"$TEMP/with_previews.contract\"")
        .replace(&format!("{}/exact_llp1223_003_d3_{}",std::env::temp_dir().display(),std::process::id()),"$TEMP")
        .replace(std::env::var("RUST_TREE").unwrap().as_str(),"$RUST");
    observe(op,s,text.as_bytes(),"")
}
pub fn verify_previews_path_json(p:&Path,q:Option<&str>,stdin:Option<&str>)->Result<serde_json::Value,Vec<CompileError>> {
    let r=contract::verify_previews_path_json(p,q.map(query),stdin);
    let s=stdin.map(str::to_owned).unwrap_or_else(||std::fs::read_to_string(p).unwrap());
    match &r {
        Ok(v)=>record_json(39,&s,v),
        Err(errors)=>observe(39,&s,&[],&errors.iter().map(|e|e.id.clone()).collect::<Vec<_>>().join(",")),
    }
    r
}
pub fn check_path(p:&Path)->contract::CheckReport {
    let r=contract::check_path(p);
    observe(40,&std::fs::read_to_string(p).unwrap(),&[],r.diagnostics.first().map_or("",|d|&d.error.id));
    r
}
pub fn check_and_fix_path(p:&Path)->Result<(contract::CheckReport,usize),String> {
    let s=std::fs::read_to_string(p).unwrap();
    let r=contract::check_and_fix_path(p);
    let after=std::fs::read_to_string(p).unwrap();
    observe(41,&s,after.as_bytes(),"");
    observe(42,&after,&[],"");
    r
}
pub fn observed_write<P:AsRef<Path>,V:AsRef<[u8]>>(p:P,v:V)->std::io::Result<()> {
    observe(43,std::str::from_utf8(v.as_ref()).unwrap(),&[],"");
    std::fs::write(p,v)
}
pub fn format(s: &str) -> Result<String, contract_syntax::SyntaxError> {
    let r = contract_syntax::fmt::format(s);
    match &r {
        Ok(p) => observe(17, s, p.as_bytes(), ""),
        Err(e) => observe(17, s, &[], &e.id),
    }
    r
}
pub fn canonical(s: &str) -> Result<String, contract_syntax::SyntaxError> {
    let r = contract_syntax::fmt::format_canonical(s);
    match &r {
        Ok(p) => observe(44, s, p.as_bytes(), ""),
        Err(e) => observe(44, s, &[], &e.id),
    }
    r
}
