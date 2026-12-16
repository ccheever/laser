pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn format(s: &str) -> Result<String, contract_syntax::SyntaxError> {
    let r = contract_syntax::fmt::format(s);
    match &r {
        Ok(p) => observe(17, s, p.as_bytes(), ""),
        Err(e) => observe(17, s, &[], &e.id),
    }
    r
}
pub fn compile_terminal(s:&str)->Result<Plan,CompileError> {
    let r=contract::compile_terminal(s);
    match &r {
        Ok(p)=>observe(27,s,&p.encode(),""),
        Err(e)=>observe(27,s,&[],&e.id),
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
pub fn compile_path_all_warned(p:&Path,m:bool)->contract::Warned {
    let r=contract::compile_path_all_warned(p,m);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    report(29,&r.0,&std::fs::read_to_string(p).unwrap());
    r
}
pub fn tests(s:&str)->Result<Vec<contract_syntax::TestDecl>,CompileError> {
    let r=contract::tests(s);
    match &r {
        Ok(rows)=>observe(30,s,contract::tests_json(rows).as_bytes(),""),
        Err(e)=>observe(30,s,&[],&e.id),
    }
    r
}
pub fn file_written(name:&str,data:&str) {
    if name.ends_with(".contract") || name.ends_with(".ts") || name.ends_with(".tsx") {
        observe(32,data,&[],"")
    } else {
        observe(33,data,&[],"")
    }
}
pub fn graph(path:&Path)->contract::SourceGraph {
    let graph=contract::source_graph(path);
    let source=std::fs::read_to_string(path).unwrap();
    observe(34,&source,&[],"");
    for p in &graph.packages {println!("package\t{}\t{}",p.name,p.version);}
    graph
}
