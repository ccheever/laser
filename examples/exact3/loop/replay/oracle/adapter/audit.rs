fn first_ids<'a>(ids:impl Iterator<Item=(&'a str,Option<&'a str>)>)->Vec<u32>{
    let mut text=Vec::new();
    let mut rows=Vec::new();
    for (command,prepare) in ids{
        for field in [Some(command),prepare] {
            rows.push(field.map_or(u64::MAX,|s|{
                let start=u32::try_from(text.len()).unwrap();
                text.extend_from_slice(s.as_bytes());
                u64::from(start)<<32|u64::from(u32::try_from(s.len()).unwrap())
            }));
        }
        rows.extend([0;3]);
    }
    let mut indices=vec![0;rows.len()/5];
    let mut slots=vec![0;indices.len()*3];
    assert!(super::abi::lo_replay_first(&text,&rows,&mut slots,&mut indices).unwrap());
    indices
}

fn provisional(command:&str,prepare:Option<&str>,unit:Option<&Unit>)->String{
    let hourly=unit.and_then(|u|u.hourly_seconds);
    let measured=unit.and_then(|u|u.measured_ms);
    let s=prepare.unwrap_or_default().as_bytes();
    let mut dst=vec![0;256+6*(command.len()+s.len())];
    let size=super::abi::lo_replay_provisional(command.as_bytes(),s,prepare.is_some(),
        hourly.is_some(),hourly.unwrap_or_default().to_bits(),measured.unwrap_or(0),&mut dst).unwrap();
    assert_ne!(size,0);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}

fn audit_hosts()->[crate::units::Platform;2]{
    [0,1].map(|i|match super::abi::lo_replay_host(i).unwrap(){
        0=>crate::units::Platform::Linux,
        1=>crate::units::Platform::Macos,
        _=>unreachable!(),
    })
}
