pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn compile_path_all_warned(path:&Path,mapped:bool)->(Output,Vec<CompileError>) {
    let r=contract::compile_path_all_warned(path,mapped);
    report(10,&r.0,&std::fs::read_to_string(path).unwrap());
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    r
}
pub fn written(name:&str,text:&str) {
    if name.ends_with(".contract") {
        observe(51,text,&[],"");
    } else {
        println!("input\t{}\t{}",hex(name),hex(text));
    }
}
pub fn command(args:&[&str],output:&std::process::Output) {
    println!("cli\t{}\t{}\t{}\t{}",args.iter().map(|arg|hex(arg)).collect::<Vec<_>>().join(","),
        output.status.code().unwrap(),hex(std::str::from_utf8(&output.stdout).unwrap()),
        hex(std::str::from_utf8(&output.stderr).unwrap()));
}
