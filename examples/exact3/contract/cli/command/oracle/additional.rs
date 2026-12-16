pub fn compile_path_all_with_warnings(p:&Path,m:bool)->contract::Warned {
    let r=contract::compile_path_all_with_warnings(p,m);
    report(10,&r.0,&std::fs::read_to_string(p).unwrap());
    r
}
pub fn written(name:&str,source:&str) {
    println!("write\t{}\t{}",hex(name),hex(source));
    if name.ends_with(".contract") { observe(36,source,&[],"") }
}
pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
