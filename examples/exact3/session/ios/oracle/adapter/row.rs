fn decode_ownership(s:&[u8])->Result<Row,String>{
    let mut fields=[0;18];
    let mut dst=vec![0;s.len()];
    let n=crate::k::ios_read_row(s,&mut fields,&mut dst).unwrap();
    if n<0 {
        // JSON struct sequences and serde's typed, location-bearing errors
        // still use the driver. The writer only creates named objects.
        return serde_json::from_slice(s).map_err(|e|format!("invalid simulator ownership: {e}; repair the pool record"))
    }
    dst.truncate(n as usize);
    let get=|i:usize|fields[i].ne(&0).then(||{
        let at=fields[i+1] as usize;
        String::from_utf8(dst[at..at+fields[i+2] as usize].to_vec()).unwrap()
    });
    Ok(Row{name:get(0).unwrap(),id:get(3).unwrap(),app:get(6),alternate:get(9),
        container:get(12).map(PathBuf::from),idle:u64::from(fields[15])|(u64::from(fields[16])<<32),
        disposable:fields[17]!=0})
}
