pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn compile_snapshot(s:&str)->(Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::testing::compile_snapshot(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(28,s,&p.encode(),""),
        Err(e)=>observe(28,s,&[],&e.id),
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
pub fn tests(s:&str)->Result<Vec<contract_syntax::TestDecl>,CompileError> {
    let r=contract::tests(s);
    match &r {
        Ok(v)=>observe(45,s,contract::tests_json(v).as_bytes(),""),
        Err(e)=>observe(45,s,&[],&e.id),
    }
    r
}
pub fn selection(table:&[u8]) {
    println!("selection\t{}",table.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
    pub fn lean_plain(s: &str, name: &str) -> Result<String, CompileError> {
        let r = contract::lean::lean_plain(s, name);
        match &r {
            Ok(p) => observe(8, s, p.as_bytes(), ""),
            Err(e) => observe(8, s, &[], &e.id),
        }
        r
    }
    pub fn lean_components(s: &str, name: &str) -> Result<String, CompileError> {
        let r = contract::lean::lean_components(s, name);
        match &r {
            Ok(p) => observe(8, s, p.as_bytes(), ""),
            Err(e) => observe(8, s, &[], &e.id),
        }
        r
    }
