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
    mut errors: Vec<LowerError>,
    unnamed: Vec<LowerError>,
) -> Result<(Plan, Option<Sites>), Vec<LowerError>> {
    let count=u32::try_from(errors.len()).unwrap();
    let plan=match result {
        Ok(value)=>Some(value),
        Err(body)=>{ errors.extend(body); None }
    };
    errors.extend(unnamed);
    let (data,rows)=pack(&errors);
    let mut order=[0;MAX_REFUSALS];
    let code=cl_ffi::cl_finish_lower_result(plan.is_some(),&data,&rows,count,&mut order).unwrap();
    match code>>32 {
        0=>Ok(plan.unwrap()),
        1=>Err(theme::shown_errors(cx,order[..code as u32 as usize].iter()
            .map(|&i|errors[i as usize].clone()).collect())),
        _=>panic!("invalid diagnostics"),
    }
}
