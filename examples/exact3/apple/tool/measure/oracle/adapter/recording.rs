// -- fn round(
k::at_measure_round(bytes,step).unwrap()
// -- fn add_row(
let storage=|n:usize|vec![0u32;16*(n+2)];
let mut span=[0;2];
let tag=k::at_measure_record_device_product(recorded.as_bytes(),after.as_bytes(),app.as_bytes(),row.as_bytes(),
    &mut storage(recorded.len()),&mut vec![0;recorded.len()],&mut storage(row.len()),&mut vec![0;row.len()],&mut span).unwrap();
let (start,end)=(span[0] as usize,span[1] as usize);
match tag{
    0=>Ok(recorded.to_owned()),
    1=>{
        eprintln!("Device ledger [{app}] ceilings changed.\nOld:\n{}\nNew:\n{row}",&recorded[start..end]);
        Ok(format!("{}{row}{}",&recorded[..start],&recorded[end..]))
    }
    2=>Ok(format!("{}\n\n{row}{}",&recorded[..start],&recorded[end..])),
    3=>Err(format!("the ledger has no {after} row").into()),
    4=>Err("invalid device ledger".into()),
    _=>Err("device ledger storage exhausted".into()),
}
