fn pc_terminal<E>(
    from:f32,end:f32,error:f32,mut probe:impl FnMut(f32,bool)->Result<(f64,bool),E>
)->Result<(bool,u64),E>{
    let mut c=pc_abi::pc_end_begin(from,end,error).unwrap();
    while c.action!=0{
        let t=if c.action==2{c.limit}else{c.clock};
        let (room,fail)=probe(f32::from_bits(t),c.action==1)?;
        c=pc_abi::pc_end_step(&c,room,fail).unwrap();
    }
    Ok((c.ok,c.work))
}
