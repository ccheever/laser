fn revision(f:impl Fn(&mut [u32],&mut [u32],&mut [u8])->std::result::Result<i64,k::LaserError>)->Result<(u8,String)>{
    let mut a=Vec::new();
    let mut b=Vec::new();
    let mut buf=Vec::new();
    loop {
        let n=f(&mut a,&mut b,&mut buf).unwrap();
        if n== -4294967297{
            let next=k::at_measure_next_capacity(a.len() as u32).unwrap() as usize;
            if next==a.len(){return Err("ledger storage exhausted".into())}
            a.resize(next,0);b.resize(next,0);
            continue
        }
        if n<0 {
            buf.resize(u32::try_from(-n).map_err(|_|"ledger storage exhausted")? as usize,0);
            continue
        }
        let mut data=Input(&buf[1..n as usize]);
        let notice=data.name();
        if !notice.is_empty(){eprintln!("{notice}")}
        return match buf[0]{
            0..=2=>Ok((buf[0],String::from_utf8(data.0.into()).unwrap())),
            3=>Err(String::from_utf8(data.0.into()).unwrap().into()),
            4=>Err("invalid device ledger".into()),
            6=>{
                let mut failures=vec![];
                while !data.0.is_empty(){failures.push(data.name())}
                finish(failures)?;
                unreachable!()
            }
            _=>Err("ledger storage exhausted".into())
        }
    }
}
// -- fn round(
let mut n=[0];
match k::at_measure_round_checked(bytes,step,true,&mut n).unwrap(){
    0=>n[0],1=>panic!("attempt to divide by zero"),
    2=>{
        // Use the actual multiplication overflow mode of this Rust build.
        let _overflow=std::hint::black_box(u64::MAX)*2;
        k::at_measure_round(bytes,step).unwrap()
    }
    _=>unreachable!()
}
// -- fn add_row(
revision(|old,fresh,out|k::at_measure_add(recorded.as_bytes(),after.as_bytes(),app.as_bytes(),row.as_bytes(),old,fresh,out)).map(|(_,text)|text)
// -- pub(crate) fn record_device_product(
let directory=product.bundle.parent().ok_or("product has no build directory")?;
let live=ledger::of_bundle(&directory.join("link.map"),&product.bundle,&product.executable)?;
let input=encoded_rows(&live);
let file=root().join("apple/ledger.toml");
let recorded=fs::read(&file).map_err(|e|e.to_string())?;
let (mode,revised)=revision(|old,fresh,out|k::at_measure_revise(&recorded,after.as_bytes(),app.as_bytes(),&input,
    product.executable_bytes,product.bundle_bytes,old,fresh,out))?;
if mode==1 {fs::write(file,revised).map_err(|e|e.to_string())?;}
Ok(())
