    let (mut left,mut right)=(0,0);
    let (mut end,mut other)=(None,None);
    for phase in 0.. {
        let request=cl_ffi::cl_expr_binary_step(op as u32,phase,left,right,motion).unwrap();
        match request {
            1|2=>left=expression_kind(&compile_value(l,asm,a,scope,locals,request==2)?),
            3|4=>right=expression_kind(&compile_value(l,asm,b,scope,locals,request==4)?),
            5=>{end=Some(asm.label());other=Some(asm.label());asm.bind_local();}
            6|12=>{instruction(asm,7,(*locals).into(),10,0);}
            7=>{instruction(asm,12,1,0,1);}
            8=>{asm.jump_if_false(other.unwrap());}
            9=>{asm.drop_local();}
            10=>{asm.jump(end.unwrap());}
            11=>{asm.place(other.unwrap());}
            13=>{asm.place(end.unwrap());}
            14=>{}
            15=>right=contract_types::infer(b,scope,&l.types.shapes).ok().as_ref().map_or(0,expression_kind),
            16=>{instruction(asm,10,Stdlib::ToString as u32,0,0);}
            17=>return Ok(Ty::Bool),
            18=>return Ok(Ty::String),
            19=>return Ok(Ty::Number),
            20=>return Ok(Ty::Unknown),
            21|22=>instruction(asm,13,op as u32,u32::from(request==22),2),
            _=>panic!("invalid binary request")
        }
    }
    unreachable!()
}

fn instruction(asm:&mut Asm,tag:u32,lo:u32,hi:u32,n:u32){
    let mut bytes=[0;16];
    let size=cl_ffi::cl_expr_fragment(tag,lo,hi,n,&mut bytes).unwrap();
    assert!(size>0 && size as usize<=bytes.len());
    asm.expressions_append(&bytes[..size as usize]);
}

fn expression_kind(t:&Ty)->u32{
    use contract_syntax::IdCarrier;
    u32::from(*t==Ty::Number) | (u32::from(t.is_string())<<1) |
        match t {Ty::Id(_,IdCarrier::Number)=>4,Ty::Id(_,IdCarrier::String)=>8,_=>0}
}
