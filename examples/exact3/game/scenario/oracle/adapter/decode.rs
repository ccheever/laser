
fn decode_drive(bytes:&[u8])->Result<Drive,String>{
    let size=u32::try_from(bytes.len()).map_err(|_|"drive exceeds the K index range")?;
    let mut st=[0;5];
    let mut values=[0;4];
    let mut inputs=Vec::new();
    let mut reader=data::Reader::new(bytes);
    let mut failure=None::<String>;
    loop{
        let cmd=scenario_k::sc_decode(&mut st,&mut values,bytes,u32::try_from(reader.position()).map_err(|_|"input offset exceeds the K index range")?,failure.is_none()).unwrap();
        match cmd{
            0=>break,
            1=>{
                reader.take(st[1] as usize-reader.position()).unwrap();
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
    let pins=bytes[st[4] as usize..].chunks_exact(16).map(|src|{
        let mut pin=[0;2];
        assert!(scenario_k::sc_read_pin(src,0,&mut pin).unwrap());
        DrivePin{tick:Tick(pin[0]),input_cursor:pin[1]}
    }).collect();
    Ok(Drive{arguments:bytes[4..st[2] as usize].to_vec(),seed:values[0],
        identity:Identity{logic:values[1],content:values[2]},inputs,pins})
}
