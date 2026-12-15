let mut state=[0;3];
let mut reply=0;
let mut bytes=&[][..];
let count=parts.len().try_into().unwrap();
#[cfg(feature="observe")]
let selected=available();
#[cfg(not(feature="observe"))]
let selected:Option<Instructions>=None;
#[cfg(feature="observe")]
let mut scalar=None;
loop {
    let op=crate::k::sw_crc_next(&mut state,count,selected.is_some(),bytes,reply).unwrap();
    #[cfg(feature="observe")]
    drop(scalar.take());
    match op {
        0=>return state[2],
        1=>{
            bytes=parts[state[1] as usize];
            #[cfg(feature="observe")]
            {scalar=Some(super::scalar_span(bytes.len()));}
        }
        2=>{
            let mut sum=Checksum(state[2]);
            update_selected(&mut sum,selected.as_ref(),parts[state[1] as usize]);
            reply=sum.0;
        }
        _=>unreachable!()
    }
}
