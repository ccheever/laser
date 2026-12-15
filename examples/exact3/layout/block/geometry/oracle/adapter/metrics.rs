fn lb_new_metrics(s:&BoxStyle,sp:&ConstraintSpace,calc:&CalcTable)->Result<Metrics,UnitDiagnostic>{
    let data=lb_metric_input(s,sp,calc);
    let mut o=[0;21];
    assert!(lb_native::lb_metric_call(&data,&mut o).unwrap());
    lb_unpack_metrics(o)
}
fn lb_status(v:u32)->Result<(),UnitDiagnostic>{
    match v {
        0=>{},
        1=>return Err(UnitDiagnostic::NanInput),
        2=>return Err(UnitDiagnostic::Saturated),
        7=>return Err(UnitDiagnostic::NeedsIntrinsicSize),
        n=>panic!("unknown metric diagnostic {n}"),
    }
    Ok(())
}
fn lb_unpack_metrics(o:[u32;21])->Result<Metrics,UnitDiagnostic>{
    lb_status(o[0])?;
    let u=|i:usize|U::from_raw(o[i] as i32);
    Ok(Metrics{
        padding:LayoutSides{top:u(1),right:u(2),bottom:u(3),left:u(4)},
        start:LayoutPoint{x:u(5),y:u(6)},edges:[u(7),u(8)],
        size:[(o[9]!=0).then(||u(11)),(o[10]!=0).then(||u(12))],
        definite:[o[13]!=0,o[14]!=0],min:[u(15),u(16)],max:[u(17),u(18)],grows:[o[19]!=0,o[20]!=0],
    })
}
