pub(super) fn root_manifest_input(bytes:&[u8])->Result<String>{
    let max=u32::MAX as usize;
    let grow=|n:usize|n.saturating_mul(2).clamp(1,max);
    let mut events=vec![0u32;bytes.len().saturating_mul(4).clamp(64,max)];
    let mut text=vec![0;bytes.len().max(128)];
    let mut output=vec![0;bytes.len().max(128)];
    loop {
        let n=ci::at_catalogue_manifest(bytes,&mut events,&mut text,&mut output).unwrap();
        if n== -4294967297 {
            if events.len()==max && text.len()==max { return Err("manifest exceeds ABI scratch".into()); }
            events.resize(grow(events.len()),0);
            text.resize(grow(text.len()),0);
            continue
        }
        let length=n.unsigned_abs() as usize;
        if length>output.len(){
            if length>max {return Err("manifest exceeds ABI range".into())}
            output.resize(length,0);
            continue
        }
        output.truncate(length);
        let value=String::from_utf8(output).unwrap();
        return if n<0 {Err(value.into())} else {Ok(value)}
    }
}
