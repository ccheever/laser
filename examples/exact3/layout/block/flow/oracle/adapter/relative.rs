pub(crate) fn flow_relative(inset:[LengthValue;4],basis:[Option<U>;2],writing:Writing,calc:&CalcTable)->Result<LayoutPoint,UnitDiagnostic> {
    let style=BoxStyle{padding:inset,writing,..Default::default()};
    let space=ConstraintSpace{percent_basis:basis,..Default::default()};
    let mut bytes=(writing.direction as u32).to_le_bytes().to_vec();
    bytes.extend(crate::geometry::lb_metric_input(&style,&space,calc));
    let mut dst=[0;3];
    assert!(lb_native::lb_flow_relative(&bytes,&mut dst).unwrap());
    match dst[0] {
        0=>Ok(pt(dst[1] as i32,dst[2] as i32)),
        1=>Err(UnitDiagnostic::NanInput),
        2=>Err(UnitDiagnostic::Saturated),
        7=>Err(UnitDiagnostic::NeedsIntrinsicSize),
        _=>unreachable!()
    }
}
