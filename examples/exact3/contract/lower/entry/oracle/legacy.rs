mod old {include!("../abi/entry.rs");}
fn single(built:bool,groups:&[Vec<LowerError>;3])->Result<(Plan,Option<Sites>),Vec<LowerError>> {
    let errors=groups.concat();
    let (data,rows)=pack(&errors);
    let mut order=[0;MAX_REFUSALS];
    let code=old::cl_finish_lower_result(built,&data,&rows,groups[0].len() as u32,&mut order).unwrap();
    match code>>32 {
        0 if code==0=>Ok(((),None)),
        1=>Err(order[..code as u32 as usize].iter().map(|&p|errors[p as usize].clone()).collect()),
        _=>panic!("invalid single-pool reply {groups:?}"),
    }
}
