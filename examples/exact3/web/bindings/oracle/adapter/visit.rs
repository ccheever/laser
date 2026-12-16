let (p, rows) = super::constants::constant_inputs(plan, code);
let mut n=256;
loop {
    let answer=crate::web_k::web_bindings_visit_answer(
        plan.code(code),&p,&rows,u32::try_from(depth).ok()?,name.as_bytes(),
        &mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],
        &mut vec![0;n],&mut vec![0;n],&mut vec![0;n]).unwrap();
    match answer {
        -1=>n=crate::web_k::next_capacity(n)?,
        0=>return None,
        1=>return Some(false),
        2=>return Some(true),
        _=>unreachable!(),
    }
}
