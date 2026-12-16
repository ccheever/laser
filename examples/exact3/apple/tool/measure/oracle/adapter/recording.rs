fn measured_text(f:impl Fn(&mut [u8])->std::result::Result<i64,k::LaserError>)->Result<String>{
    let mut buf=vec![];
    let mut n=f(&mut buf).unwrap();
    if n<0{
        let size=u32::try_from(-n).map_err(|_|"ledger storage exhausted")?;
        buf.resize(size as usize,0);
        n=f(&mut buf).unwrap();
    }
    assert_eq!(n,buf.len() as i64);
    Ok(String::from_utf8(buf).unwrap())
}
// -- fn round(
k::at_measure_round(bytes,step).unwrap()
// -- fn add_row(
let storage=|n:usize|vec![0u32;16*(n+2)];
let mut span=[0;2];
let tag=k::at_measure_record_device_product(recorded.as_bytes(),after.as_bytes(),app.as_bytes(),row.as_bytes(),
    &mut storage(recorded.len()),&mut vec![0;recorded.len()],&mut storage(row.len()),&mut vec![0;row.len()],&mut span).unwrap();
let (start,end)=(span[0] as usize,span[1] as usize);
match tag{
    0|2=>(),
    1=>eprintln!("Device ledger [{app}] ceilings changed.\nOld:\n{}\nNew:\n{row}",&recorded[start..end]),
    3=>return Err(format!("the ledger has no {after} row").into()),
    4=>return Err("invalid device ledger".into()),
    _=>return Err("device ledger storage exhausted".into()),
}
measured_text(|dst|k::at_measure_splice(recorded.as_bytes(),row.as_bytes(),tag,span[0],span[1],dst))
// -- pub(crate) fn record_device_product(
let directory=product.bundle.parent().ok_or("product has no build directory")?;
let live=ledger::of_bundle(&directory.join("link.map"),&product.bundle,&product.executable)?;
let input=encoded_rows(&live);
let row=measured_text(|dst|k::at_measure_row(app.as_bytes(),&input,product.executable_bytes,product.bundle_bytes,dst))?;
let file=root().join("apple/ledger.toml");
let recorded=fs::read_to_string(&file).map_err(|e|e.to_string())?;
let revised=add_row(&recorded,after,app,&row)?;
let limits=parse_device_limits(&revised)?;
let sizes=Sizes{executable_bytes:product.executable_bytes,bundle_bytes:product.bundle_bytes};
finish(check_size(app,&live,&sizes,product_limit(&limits,app)?).failures)?;
if k::at_measure_write(true,recorded.as_bytes(),revised.as_bytes()).unwrap(){
    fs::write(file,revised).map_err(|e|e.to_string())?;
}
Ok(())
