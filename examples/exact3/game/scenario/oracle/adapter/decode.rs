
fn decode_drive(bytes:&[u8])->Result<Drive,String>{
    read_drive(bytes,bytes.len()>u32::MAX as usize)
}
fn read_drive(bytes:&[u8],windowed:bool)->Result<Drive,String>{
    let size=bytes.len() as u64;
    let mut st=[0;5];
    let mut values=[0;4];
    let mut inputs=Vec::new();
    let mut reader=data::Reader::new(bytes);
    let mut failure=None::<String>;
    loop{
        let pos=usize::try_from(st[1]).unwrap();
        let window=&bytes[pos..bytes.len().min(pos.saturating_add(28))];
        let cmd=if windowed {scenario_k::sc_decode_window(&mut st,&mut values,window,size,reader.position() as u64,failure.is_none()).unwrap()} else {
            let mut local=st.map(|v|u32::try_from(v).unwrap());
            let result=scenario_k::sc_decode(&mut local,&mut values,bytes,reader.position().try_into().unwrap(),failure.is_none()).unwrap();
            st=local.map(u64::from);
            result
        };
        match cmd{
            6=>continue,
            0=>break,
            1=>{
                reader.take(usize::try_from(st[1]).unwrap()-reader.position()).unwrap();
                match <InputEvent as data::Data>::decode(&mut reader){
                    Ok(event)=>inputs.push(DriveInput{enqueue:Tick(values[3]),event}),
                    Err(e)=>failure=Some(e.to_string()),
                }
            }
            2..=4=>{
                let mut msg=[0;96];
                let n=scenario_k::sc_decode_error(cmd,st[1],size,&mut msg).unwrap();
                return Err(String::from_utf8(msg[..n as usize].to_vec()).unwrap());
            }
            5=>return Err(failure.unwrap()),
            _=>unreachable!()
        }
    }
    let pins=bytes[usize::try_from(st[4]).unwrap()..].chunks_exact(16).map(|src|{
        let mut pin=[0;2];
        assert!(scenario_k::sc_read_pin(src,0,&mut pin).unwrap());
        DrivePin{tick:Tick(pin[0]),input_cursor:pin[1]}
    }).collect();
    Ok(Drive{arguments:bytes[4..usize::try_from(st[2]).unwrap()].to_vec(),seed:values[0],
        identity:Identity{logic:values[1],content:values[2]},inputs,pins})
}
