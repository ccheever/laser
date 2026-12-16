use crate::measure_ffi as k;
fn encoded_rows(rows:&Ledger)->Vec<u8>{
    let mut bytes=Vec::new();
    for (name,n) in rows{
        framed(&mut bytes,name.as_bytes());
        bytes.extend(n.to_le_bytes());
    }
    bytes
}
fn framed(dst:&mut Vec<u8>,s:&[u8]){
    dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend(s);
}
fn pack_product(dst:&mut Vec<u8>,app:&str,exe:Option<u64>,bundle:Option<u64>,rows:Option<Vec<u8>>){
    framed(dst,app.as_bytes());
    dst.push(exe.is_some() as u8 | (bundle.is_some() as u8)<<1 | (rows.is_some() as u8)<<2);
    dst.extend(exe.unwrap_or_default().to_le_bytes());
    dst.extend(bundle.unwrap_or_default().to_le_bytes());
    framed(dst,&rows.unwrap_or_default());
}
fn assess(limits:&[u8],products:&[u8])->Result<SizeCheck>{
    let mut buf=vec![];
    let width=k::at_measure_assess(limits,products,&mut buf).unwrap();
    buf.resize(u32::try_from(-width).map_err(|_|"invalid measurement")? as usize,0);
    assert_eq!(k::at_measure_assess(limits,products,&mut buf).unwrap(),-width);
    let mut input=Input(&buf);
    let mut errors=Input(input.0);
    let n=input.index();
    errors.0=input.take(n);
    let mut result=SizeCheck::default();
    while !errors.0.is_empty(){result.failures.push(errors.name());}
    while !input.0.is_empty(){result.advice.push(input.name());}
    Ok(result)
}
// -- pub fn check_product(
let limits=measure_limits(include_str!("../../ledger.toml"))?;
let mut products=vec![];
pack_product(&mut products,app,Some(product.executable_bytes),Some(product.bundle_bytes),Some(encoded_rows(&product.ledger)));
let result=assess(&limits,&products)?;
for message in result.advice {eprintln!("{message}")}
if result.failures.is_empty(){Ok(())}else{Err(result.failures.join("\n").into())}
// -- fn check_size(
let mut limits=vec![0];
framed(&mut limits,app.as_bytes());
limits.extend(limit.executable_bytes.to_le_bytes());
limits.extend(limit.bundle_bytes.to_le_bytes());
limits.extend((limit.groups.len() as u32).to_le_bytes());
limits.extend(encoded_rows(&limit.groups));
let mut products=vec![];
pack_product(&mut products,app,Some(actual.executable_bytes),Some(actual.bundle_bytes),Some(encoded_rows(measured)));
assess(&limits,&products).unwrap()
// -- fn component_step(
k::at_measure_page(2,bytes).unwrap()
// -- fn byte_debt(
let mut value=[0];
let code=k::at_measure_debt(owed.is_some(),interim,owed.unwrap_or_default(),measured,&mut value).unwrap();
let debt=match code{
    0=>return Ok(Value::Null),
    1=>return Err("device.hello.owed is required while engine names an interim; restore the M0 ceiling".into()),
    2=>i128::from(value[0]),3=>-i128::from(value[0]),_=>unreachable!()
};
let owed=owed.unwrap();
eprintln!("hello interim byte debt: {measured} - {owed} = {debt} bytes");
Ok(json!({"measured":measured,"owed":owed,"debt":debt}))
