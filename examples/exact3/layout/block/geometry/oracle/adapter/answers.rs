fn lb_value_query(data:Vec<u8>)->LbWords{
    let mut o=[0;21];
    assert!(lb_native::lb_value_call(&data,&mut o).unwrap());
    o
}
fn lb_unpack_sides(o:LbWords)->Result<LayoutSides,UnitDiagnostic>{
    lb_status(o[0])?;
    let u=|i:usize|U::from_raw(o[i] as i32);
    Ok(LayoutSides{top:u(1),right:u(2),bottom:u(3),left:u(4)})
}
