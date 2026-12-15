pub fn transcode_record_to_astc4x4(rgba_record:&[u8])->Result<Vec<u8>,Fault>{
    let mut record=Vec::new();
    loop {
        let n=ab_bridge::ab_transcode_record_to_astc4x4(rgba_record,&mut record).unwrap();
        if n<0 {
            let why=["invalid model picture record","expected an uncompressed RGBA8 model picture record",
                "missing mip level in model picture record","invalid ASTC 4x4 mip chain"][(-n-1) as usize];
            return Err(Fault::new("A-model-picture",why.into(),"supply a valid uncompressed RGBA8 model picture record"));
        }
        if n as usize==record.len(){return Ok(record)}
        record.resize(n as usize,0);
    }
}
