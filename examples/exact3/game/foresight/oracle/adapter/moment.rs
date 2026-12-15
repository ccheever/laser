fn result(r: port_ffi::FsResult, id: Option<Identity>)->Result<port_ffi::FsResult,MomentRefusal>{
    use MomentRefusal::*;
    Err(match r.code {
        0=>return Ok(r),
        1=>NotPng,2=>TruncatedChunk,3=>CorruptCrc{chunk:(u32::try_from(r.size).unwrap()).to_be_bytes()},
        4=>NoMomentChunk,5=>InvalidMagic,6=>UnsupportedVersion{found:u16::try_from(r.size).unwrap()},
        7=>Oversized{bytes:usize::try_from(r.size).unwrap(),max:MAX_MOMENT_BYTES},
        8=>IdentityMismatch{expected:id.unwrap(),found:Identity{logic:r.logic,content:r.content}},
        10=>panic!("rgba buffer must match width * height * 4"),
        _=>panic!("unexpected output request {r:?}")
    })
}
fn write(mut call:impl FnMut(&mut [u8])->port_ffi::FsResult)->Result<Vec<u8>,MomentRefusal>{
    let mut bytes=Vec::new();
    let mut r=call(&mut bytes);
    if r.code==9 {
        bytes.resize(usize::try_from(u32::try_from(r.size).expect("output exceeds K slice range")).unwrap(),0);
        r=call(&mut bytes);
    }
    bytes.truncate(usize::try_from(result(r,None)?.size).unwrap());
    Ok(bytes)
}
pub fn encode_playable_png(w:u32,h:u32,rgba:&[u8],m:&PlayableMoment)->Result<Vec<u8>,MomentRefusal>{
    write(|dst|port_ffi::fs_encode_playable_png(w,h,rgba,&m.save_bytes,m.identity.logic,m.identity.content,m.tick.0,dst).unwrap())
}
pub fn inject_moment_into_png(png:&[u8],m:&PlayableMoment)->Result<Vec<u8>,MomentRefusal>{
    write(|dst|port_ffi::fs_scan(png,&m.save_bytes,dst,true,false,m.identity.logic,m.identity.content,m.tick.0).unwrap())
}
pub fn decode_playable_png(png:&[u8],id:Option<Identity>)->Result<PlayableMoment,MomentRefusal>{
    let i=id.unwrap_or_default();
    let mut save_bytes=Vec::new();
    let decode=|dst:&mut [u8]|port_ffi::fs_decode(png,id.is_some(),i.logic,i.content,dst).unwrap();
    let mut r=decode(&mut save_bytes);
    if r.code==9 {
        save_bytes.resize(usize::try_from(u32::try_from(r.size).expect("output exceeds K slice range")).unwrap(),0);
        r=decode(&mut save_bytes);
    }
    let r=result(r,id)?;
    Ok(PlayableMoment{identity:Identity{logic:r.logic,content:r.content},tick:Tick(r.tick),save_bytes})
}
