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
fn symbol_errors(app:&str,m:&Ledger,r:&Ledger,exe:u64,bundle:u64)->Vec<String>{
    let mut input=Vec::new();
    framed(&mut input,app.as_bytes());
    framed(&mut input,&encoded_rows(m));
    input.extend(encoded_rows(r));
    let mut dst=Vec::new();
    let n=k::at_ledger_check(&input,exe,bundle,&mut dst).unwrap();
    if n<0 {
        dst.resize(u32::try_from(-n).unwrap() as usize,0);
        assert_eq!(k::at_ledger_check(&input,exe,bundle,&mut dst).unwrap(),-n);
    }
    let mut data=dst.as_slice();
    let mut failures=vec![];
    while !data.is_empty(){
        let size=u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        failures.push(String::from_utf8(data[4..4+size].into()).unwrap());
        data=&data[4+size..];
    }
    failures
}
// -- fn check_size(
let mut result=SizeCheck{
    failures:symbol_errors(app,measured,&limit.groups,actual.executable_bytes,actual.bundle_bytes),
    advice:vec![]
};
for (i,((field,ceiling,_),now)) in limit.totals().into_iter().zip([actual.executable_bytes,actual.bundle_bytes]).enumerate(){
    let mut next=[0];
    match k::at_ratchets_check_product(i as u32,now,ceiling,&mut next).unwrap(){
        0=>(),
        1=>result.failures.push(format!("{app} {field}: measured {now} bytes exceeds ceiling {ceiling} bytes. Remove bytes.")),
        2=>result.advice.push(format!("{app} {field}: measured {now} bytes against ceiling {ceiling} bytes. Lower the ceiling to {} bytes in apple/ledger.toml.",next[0])),
        _=>unreachable!()
    }
}
result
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
