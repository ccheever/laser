fn record(input:Vec<u8>,v:Reply) {
    let words=input.chunks_exact(4).map(|s|u32::from_le_bytes(s.try_into().unwrap())).collect::<Vec<_>>();
    lb_native::record_packet(&words,&v);
}
fn new_result(r:&Result<PositionedBox,UnitDiagnostic>)->Reply {
    let mut v=[0;32];
    match r {
        Err(e)=>v[0]=match e{UnitDiagnostic::NanInput=>1,UnitDiagnostic::Saturated=>2,UnitDiagnostic::NeedsIntrinsicSize=>7,_=>panic!("{e:?}")},
        Ok(b)=>{
            v[1..7].copy_from_slice(&cb(b.containing));
            for (i,x) in b.insets.iter().enumerate(){v[7+2*i..9+2*i].copy_from_slice(&optional(*x));}
            v[15..19].copy_from_slice(&sides(b.margin));
            v[19]=b.inline as u32;
            for axis in 0..2 {
                v[20+axis]=w(b.space.percent_basis[axis].unwrap());
                let Available::Definite(x)=b.space.available[axis] else {unreachable!()};
                v[22+axis]=w(x);
                if let Some((val,d))=b.space.fixed[axis]{assert!(d.0);v[24+2*axis]=1;v[25+2*axis]=w(val);}
            }
            v[31]=b.space.new_formatting_context as u32;
        }
    }
    v
}
fn step_result(b:&PositionedBox,result:&PositionedStep)->Reply{
    let mut v=[0;32];
    match result{
        PositionedStep::Ask(q)=>{
            let Available::Definite(x)=b.space.available[0] else{unreachable!()};
            v[22]=w(x);
            v[28]=match q.kind{QuestionKind::Intrinsic(_)=>1,QuestionKind::Layout(_)=>2,_=>unreachable!()};
            assert_eq!(v[28],b.stage as u32);
        }
        PositionedStep::Place(_,p)=>{v[28]=3;v[29]=w(p.x);v[30]=w(p.y);}
    }
    v
}
#[cfg(debug_assertions)]
fn seed_result(e:OutOfFlow)->Reply{
    let mut v=[0;32];v[1]=w(e.static_position.x);v[2]=e.static_writing.direction as u32;
    if let Some(r)=e.static_rect{v[3]=r.align[0] as u32;v[4]=r.align[1] as u32;}
    v
}
