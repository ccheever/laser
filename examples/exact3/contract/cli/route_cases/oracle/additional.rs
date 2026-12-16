pub fn compile_warned(s: &str) -> (Result<Plan,CompileError>,Vec<CompileError>) {
    let r=contract::compile_warned(s);
    for e in &r.1 { println!("warning\t{}\t{}",e.id,e.span.line); }
    match &r.0 {
        Ok(p)=>observe(22,s,&p.encode(),""),
        Err(e)=>observe(22,s,&[],&e.id),
    }
    r
}
pub fn page_decode(bytes: &[u8]) -> Result<Plan, exact_plan::PlanError> {
    let result=Plan::decode(bytes);
    let code=match &result {
        Err(exact_plan::PlanError::BadReference{table:"resource_pages",row:0,field:"query_key_expr"})=>2,
        Err(exact_plan::PlanError::BadReference{table:"resource_pages",row:0,field:"args"})=>5,
        _=>panic!("unexpected page answer {:?}",result.as_ref().err()),
    };
    let data: String=bytes.iter().map(|b|format!("{b:02x}")).collect();
    println!("page\t{code}\t{data}");
    result
}
