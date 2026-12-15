type Reply=Result<Folding,Vec<Diagnostic>>;
/// Parse and check.
pub fn check(src:&str,vocab:&Vocab)->Reply{
    let parsed=parse(src);
    match k::forma_check(parsed.is_ok()).unwrap(){
        0=>Err(parsed.unwrap_err()),
        1=>check_design(parsed.unwrap(),vocab),
        _=>unreachable!()
    }
}
/// Check with reuse.
pub fn check_design_cached(d:Design,v:&Vocab)->Reply{
    match k::forma_check_design_cached(cfg!(test)).unwrap(){
        true=>checked::cached(d,v,check_design),
        false=>check_design(d,v)
    }
}
fn combine(s:&[u8],checked:&[Diagnostic],icons:&[Diagnostic],kinds:&[u32])->Vec<Diagnostic>{
    let a=packet::errors(checked);
    let b=packet::errors(icons);
    let mut order=false;
    let raw=loan(|dst|{
        let result=k::forma_combine(s,&a,&b,kinds,dst).unwrap();
        order=result>>32!=0;
        result as u32
    });
    if !order{return diagnostics(&raw)}
    let mut work=vec![0;raw.len()/8];
    diagnostics(&loan(|dst|k::forma_order_errors(&raw,&mut work,dst).unwrap()))
}
/// Check a design.
pub fn check_design(mut design:Design,vocab:&Vocab)->Reply{
    let mut phase=0;
    let mut errors=vec![];let mut icons=vec![];let mut refused=vec![];
    let mut checked=None;let mut data=vec![];
    loop{
        phase=k::forma_check_design(phase,errors.len() as u32).unwrap();
        match phase{
            0=>return Err(errors),
            1=>errors=bound::preflight(&design),
            2=>{
                icon::aliased(&mut design.icons);
                (icons,refused)=icon::check(&design.icons,&design.tokens);
            }
            3=>{
                data=packet::design(&design,vocab);
                let out=loan(|dst|k::forma_strip_icons(&data,dst).unwrap());
                let mut r=View(&out);
                let mut colors=None;
                while !r.0.is_empty(){
                    let t=&mut colors.get_or_insert_with(||design.clone()).tokens[r.word() as usize];
                    t.kind=None;t.value.value=r.text();t.whens.clear()
                }
                checked=Some(check::check(colors.as_ref().unwrap_or(&design),vocab));
            }
            4=>{
                let (messages,kinds):(&[Diagnostic],Vec<u32>)=match checked.as_ref().unwrap(){
                    Ok((ts,_,_))=>(&[],ts.iter().map(|t|t.kind as u32).collect()),
                    Err((ds,ks))=>(ds,ks.iter().map(|k|*k as u32).collect()),
                };
                errors=combine(&data,messages,&refused,&kinds)
            }
            5=>{
                let (tokens,tuples,dials)=checked.unwrap().unwrap();
                let s=packet::checked(&design,vocab,&tokens,tuples);
                let mut work=vec![0;6*tokens.len()+3];
                let b=loan(|dst|k::forma_publish(&s,&mut work,dst).unwrap());
                let mut r=View(&b);
                let fallbacks=(0..tokens.len()).map(|_|match r.word(){
                    0=>None,1=>Some([r.text(),r.text()]),_=>unreachable!()
                }).collect();
                return Ok(Folding{design,tokens,icons,tuples,warnings:diagnostics(r.0),fallbacks,
                    dials:dials.iter().map(ir::dial_text).collect()})
            }
            _=>unreachable!()
        }
    }
}
