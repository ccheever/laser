fn write_sound(src:&[u8],packed:bool)->Result<Vec<u8>,String>{
    let (mut info,mut msg)=([0;4],[0;128]);
    let (mut pcm,mut wire,mut dst)=(vec![],vec![],vec![]);
    loop{
        match ab_bridge::ab_make_pcm(src,packed,&mut info,&mut pcm,&mut wire,&mut dst,&mut msg).unwrap(){
            0=>return Ok(dst),
            1=>return Err(String::from_utf8(msg[..info[3]as usize].to_vec()).unwrap()),
            2=>{
                pcm.resize(info[2]as usize,0);
                wire.resize(2*pcm.len(),0);
                dst.resize(16+wire.len(),0);
            }
            _=>return Err("does not fit in memory".into()),
        }
    }
}
