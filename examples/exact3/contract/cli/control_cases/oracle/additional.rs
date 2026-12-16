pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn compile_path_source_mapped(p:&Path,s:&str)->Result<(Plan,contract::SourceMap),CompileError>{
    let r=contract::compile_path_source_mapped(p,s);
    match &r {
        Ok((p,_))=>observe(23,s,&p.encode(),""),
        Err(e)=>observe(23,s,&[],&e.id),
    }
    r
}
pub fn denied(row:&str,value:&str)->Option<String>{
    let r=contract_lower::anatomy::slot::denied(row,value);
    use exact_kernel_style::style::{relative,theme::typeface};
    let (mut attr,mut arg)=(row,value);
    if row=="font" {
        if let Some(parts)=typeface::parts(value.trim()){
            attr="font-size";
            arg=parts.size;
        }
    }
    let (reply,det) = if attr=="transform" {
        if let Some(t)=exact_kernel_style::svg::transform::TransformList::parse(value.trim()) {
            let [a,b,c,d,..]=t.matrix().map(f64::from);
            (4,a*d-b*c)
        } else { (0,0.0) }
    } else {
        let v=arg.trim();
        (u32::from(relative::text_style(v).is_some() || relative::named_length(v).is_some()),0.0)
    };
    println!("deny\t{}\t{}\t{reply}\t{det:?}\t{}",hex(attr),hex(arg),hex(r.as_deref().unwrap_or("")));
    observe(24,value,row.as_bytes(),r.as_deref().unwrap_or(""));
    r
}
pub fn params_of(p:&Path)->contract::forma_params::AppParams {
    let r=contract::forma_params::params_of(p);
    let s=std::fs::read_to_string(p).unwrap();
    observe(25,&s,&[],"");
    r
}
pub fn library(p:&contract::forma_params::AppParams,d:Option<&exact_forma::Design>)->serde_json::Value{
    let r=contract::forma_params::library(p,d);
    println!("library\t{}",hex(&r.to_string()));
    r
}
pub fn design(s:&str)->Result<exact_forma::Design,Vec<exact_forma::Diagnostic>>{
    let r=exact_forma::parse(s);
    observe(26,s,&[],"");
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
