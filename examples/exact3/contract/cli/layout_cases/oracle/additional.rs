pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
