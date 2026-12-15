    let mut raw=vec![0;MAX_JSON_LINE_BYTES+1];
    let mut used=0;
    loop{
        let buf=reader.fill_buf()?;
        let progress=pt::pt_line(buf,&mut raw,used).unwrap();
        reader.consume(progress as u32 as usize);
        used=((progress>>32)&0xffffff) as u32;
        match progress>>56{
            0|2=>continue,
            1=>{
                let bytes=&raw[..used as usize];
                if pt::pt_bytes_valid(bytes).unwrap(){
                    let reply=handle_json_line(session,std::str::from_utf8(bytes).unwrap());
                    writeln!(writer,"{reply}")?;
                }else{
                    writeln!(writer,"{{\"ok\":false,\"refused\":\"invalid_json\",\"phase\":\"validate\",\"may_have_applied\":false,\"message\":\"request line is not valid UTF-8\"}}")?;
                }
                writer.flush()?;
                used=0;
            }
            3=>return Ok(()),
            _=>unreachable!()
        }
    }
}
