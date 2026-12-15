pub fn transcode_record_to_astc4x4(rgba_record:&[u8])->Result<Vec<u8>,Fault>{
    let mut record=Vec::new();
    loop {
        let n=ab_bridge::ab_transcode_record_to_astc4x4(rgba_record,&mut record).unwrap();
        if n<0 {return Err(compress::texture_fault((10-n)as u32,0,0,&[]));}
        if n as usize==record.len(){return Ok(record)}
        record.resize(n as usize,0);
    }
}
