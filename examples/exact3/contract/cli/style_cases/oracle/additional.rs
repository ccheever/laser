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
pub fn vocab(args:&[&str])->std::io::Result<std::process::Output> {
    let output=std::process::Command::new(env!("CARGO_BIN_EXE_contract")).args(args).output()?;
    println!("vocab\t{}\t{}\t{}\t{}",args[1..].join(","),output.status.code().unwrap(),hex(std::str::from_utf8(&output.stdout).unwrap()),hex(std::str::from_utf8(&output.stderr).unwrap()));
    Ok(output)
}
pub fn formatting(file:&Path,canonical:bool,output:std::process::Output)->std::process::Output {
    let s=std::fs::read_to_string(file).unwrap();
    let err=std::str::from_utf8(&output.stderr).unwrap().replace(file.parent().unwrap().to_str().unwrap(),"$DIR");
    println!("fmt\t{}\t{}",canonical,output.status.code().unwrap());
    observe(31,&s,&output.stdout,&hex(&err));
    output
}
pub fn information(id:&str) ->bool {
    let r=contract_lower::warning_rank::information(id);
    println!("info\t{id}\t{r}");
    r
}
