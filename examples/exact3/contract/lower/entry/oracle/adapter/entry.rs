fn gate(holes: &[contract_syntax::Span], mapped: bool, instances: bool, root: contract_syntax::Span)
    -> Result<(),Vec<LowerError>>
{
    let mut dst=[0;200];
    let reply=cl_ffi::cl_entry_gate(holes.len().try_into().unwrap(),mapped,instances,&mut dst).unwrap();
    if reply==0 {return Ok(());}
    let (key,msg)=std::str::from_utf8(&dst[..reply as u32 as usize]).unwrap().split_once('\0').unwrap();
    let id=match key {
        "lower-typed-hole"=>"lower-typed-hole",
        "lower-source-sites"=>"lower-source-sites",
        _=>unreachable!(),
    };
    Err((0..(reply>>32) as usize).map(|i|LowerError {
        id, message:msg.into(),span:holes.get(i).copied().unwrap_or(root)
    }).collect())
}

fn check_no_typed_holes(file: &contract_syntax::File) -> Result<(),Vec<LowerError>> {
    gate(&file.typed_holes(),false,false,Default::default())
}

fn finish_lower_result(
    cx: &LowerCx,
    result: Result<(Plan, Option<Sites>), Vec<LowerError>>,
    assets: Vec<LowerError>,
    unnamed: Vec<LowerError>,
) -> Result<(Plan, Option<Sites>), Vec<LowerError>> {
    let (plan,body)=match result {
        Ok(value)=>(Some(value),Vec::new()),
        Err(errors)=>(None,errors),
    };
    let (a,ar)=pack(&assets);
    let (b,br)=pack(&body);
    let (c,cr)=pack(&unnamed);
    let mut order=[0;MAX_REFUSALS];
    let code=cl_ffi::cl_entry_batches(plan.is_some(),&a,&ar,&b,&br,&c,&cr,&mut order).unwrap();
    let groups=[assets,body,unnamed];
    match code>>32 {
        0=>Ok(plan.unwrap()),
        1=>Err(theme::shown_errors(cx,order[..code as u32 as usize].iter()
            .map(|&p|groups[(p>>32) as usize][p as u32 as usize].clone()).collect())),
        _=>panic!("invalid diagnostics"),
    }
}
