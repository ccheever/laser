    let result=exact_layout::relative_offset(inset,basis,writing,calc);
    let out=match result {
        Ok(p)=>[0,p.x.raw() as u32,p.y.raw() as u32],
        Err(UnitDiagnostic::NanInput)=>[1,0,0],
        Err(UnitDiagnostic::Saturated)=>[2,0,0],
        Err(UnitDiagnostic::NeedsIntrinsicSize)=>[7,0,0],
        Err(e)=>panic!("{e:?}"),
    };
    let row=bytes.chunks_exact(4).map(|v|u32::from_le_bytes(v.try_into().unwrap())).collect::<Vec<_>>();
    record_packet(&row,&out);
    result
}
