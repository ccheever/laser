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
pub fn compile_inline(s:&str)->Result<Plan,CompileError> {
    let r=contract::compile_inline(s);
    match &r {
        Ok(p)=>observe(46,s,&p.encode(),""),
        Err(e)=>observe(46,s,&[],&e.id),
    }
    r
}
pub fn compile_path_mapped_inline(p:&Path,dev:bool)->Result<(Plan,contract::SourceMap),Vec<CompileError>> {
    let s=std::fs::read_to_string(p).unwrap();
    let r=contract::compile_path_mapped_inline(p,dev);
    match &r {
        Ok((plan,_))=>observe(47,&s,&plan.encode(),""),
        Err(e)=>observe(47,&s,&[],&e[0].id),
    }
    r
}
pub fn compile_path_for_verification(p:&Path)->Result<(Plan,contract::SourceMap),CompileError>{
    let s=std::fs::read_to_string(p).unwrap();
    let r=contract::compile_path_for_verification(p);
    match &r {
        Ok((plan,_))=>observe(48,&s,&plan.encode(),""),
        Err(e)=>observe(48,&s,&[],&e.id),
    }
    r
}
pub fn load_program(p:&Path)->Result<(contract_syntax::File,contract_syntax::Expanded),Vec<CompileError>> {
    let s=std::fs::read_to_string(p).unwrap();
    let r=contract::load_program(p);
    match &r {
        Ok(_)=>observe(49,&s,&[],""),
        Err(e)=>observe(49,&s,&[],&e[0].id),
    }
    r
}
pub fn observed_write<P:AsRef<Path>,V:AsRef<[u8]>>(p:P,v:V)->std::io::Result<()> {
    observe(50,std::str::from_utf8(v.as_ref()).unwrap(),&[],"");
    std::fs::write(p,v)
}
