pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn compile_path_mapped(p:&Path)->Result<(Plan,contract::SourceMap),CompileError> {
    let r=contract::compile_path_mapped(p);
    let s=std::fs::read_to_string(p).unwrap();
    match &r {
        Ok((plan,_))=>observe(35,&s,&plan.encode(),""),
        Err(e)=>observe(35,&s,&[],&e.id),
    }
    r
}
pub fn written(name:&str,source:&str) {
    println!("write\t{}",hex(name));
    observe(36,source,&[],"")
}
pub fn symbols_json(p: &Path,name: Option<&str>) -> Result<String,contract::PartialSymbols> {
    let s = std::fs::read_to_string(p).unwrap();
    let r = contract::symbols_json(p,name);
    match &r {
        Ok(text) => {
            let dir=p.parent().unwrap();
            let mut fixed=text.clone();
            for parent in [dir.to_owned(),dir.canonicalize().unwrap()] {
                let key=serde_json::to_string(&parent).unwrap();
                fixed=fixed.replace(&key[1..key.len()-1],"$APP");
            }
            observe(19, &s,fixed.as_bytes(), "")
        },
        Err(_) => panic!("symbols query failed"),
    }
    r
}
