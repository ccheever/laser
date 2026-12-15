    let mut rows=vec![0;3*(plan.code.len()/5)];
    let n=k::web_data_reads(&plan.code,&mut rows).unwrap();
    if n<0 { return Err(format!("cannot read plan code (DecodeError {{ pc: {} }})",-2-n)); }
    Ok(rows[..n as usize].chunks_exact(3).map(|r|exact_plan::bytecode::Instruction{
        pc:r[0] as usize,op:Opcode::from_wire(r[1] as u8).unwrap(),args:[r[2] as u64,0,0],number:0.0,
    }).collect())
}
