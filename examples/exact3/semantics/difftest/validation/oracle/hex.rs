fn hex(bytes:&[u8])->String {
    hex_parts(bytes, u32::MAX as usize / 2)
}

fn hex_parts(mut bytes:&[u8], limit:usize)->String {
    let mut dst=Vec::new();
    loop {
        let (part,rest)=bytes.split_at(bytes.len().min(limit));
        let offset=dst.len();
        dst.resize(offset+part.len()*2,0);
        let n=crate::dt_ffi::dt_lower_hex(part,&mut dst[offset..]).unwrap();
        dst.truncate(offset+n as usize);
        if rest.is_empty(){return String::from_utf8(dst).unwrap()}
        bytes=rest;
    }
}
