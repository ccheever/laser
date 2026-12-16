    let step=|mode,s:&[u8]|bridge::write(|dst|bridge::ffi::at_packages_native(mode,s,dst));
    let target=match step(1,&[])?.as_slice() {
        [2]=>exact_module_schema::Target::Ios,
        _=>unreachable!()
    };
    let result=local::resolve(plan,app_dir,target);
    let reply=match &result{
        Ok(p)=>step(3,&[p.selected() as u8,canvas as u8,resident as u8]),
        Err(msg)=>step(2,msg.as_bytes())
    }?;
    match reply[0]{
        0=>result,
        1=>Err(std::str::from_utf8(&reply[1..]).unwrap().to_owned()),
        _=>unreachable!()
    }
