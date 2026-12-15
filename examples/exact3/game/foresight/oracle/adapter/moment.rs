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
    let plan=port_ffi::fs_png_plan(w,h,rgba.len() as u64,m.save_bytes.len() as u64,&[],true).unwrap();
    if plan.code==11 { panic!("attempt to multiply with overflow"); }
    if plan.code==10 {
        assert_eq!(rgba.len() as u64,plan.size,"rgba buffer must match width * height * 4");
    }
    let raw=result(plan,None)?.size;
    if raw>=65535 { return image_windows(w,h,rgba,m,raw); }
    write(|dst|port_ffi::fs_encode_playable_png(w,h,rgba,&m.save_bytes,m.identity.logic,m.identity.content,m.tick.0,dst).unwrap())
}
pub fn inject_moment_into_png(png:&[u8],m:&PlayableMoment)->Result<Vec<u8>,MomentRefusal>{
    if png.len()>=65535 || m.save_bytes.len()>=65535 {
        let mut bytes=Vec::new();
        scan_windows(png,Some(m),None,&mut bytes)?;
        return Ok(bytes);
    }
    write(|dst|port_ffi::fs_scan(png,&m.save_bytes,dst,true,false,m.identity.logic,m.identity.content,m.tick.0).unwrap())
}
pub fn decode_playable_png(png:&[u8],id:Option<Identity>)->Result<PlayableMoment,MomentRefusal>{
    if png.len()>=65535 {
        return Ok(scan_windows(png,None,id,&mut Vec::new())?.unwrap());
    }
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

// The host advances borrowed windows and publishes K's output slices. No
// full-image length crosses the slice ABI, even for a multi-GiB input.
fn image_windows(w:u32,h:u32,mut rgba:&[u8],m:&PlayableMoment,raw:u64)->Result<Vec<u8>,MomentRefusal>{
    let prefix=|dst:&mut [u8]|port_ffi::fs_prefix(w,h,&m.save_bytes,m.identity.logic,m.identity.content,m.tick.0,true,dst).unwrap();
    let mut out=vec![0;usize::try_from(prefix(&mut []).size).unwrap()];
    let mut crc=result(prefix(&mut out),None)?.at;
    let mut adler=1;
    let mut pos=0u64;
    while pos<raw {
        let start=out.len();
        out.resize(start+65540,0);
        let part=port_ffi::fs_block(w,pos,raw-pos,&rgba[..rgba.len().min(65535)],adler,crc,&mut out[start..]).unwrap();
        assert!(part.written>5);
        out.truncate(start+part.written as usize);
        rgba=&rgba[part.read as usize..];
        pos+=u64::from(part.written-5);
        adler=part.adler;
        crc=part.crc;
    }
    assert!(rgba.is_empty());
    let mut tail=[0;20];
    let n=port_ffi::fs_trailer(adler,crc,&mut tail).unwrap();
    out.extend_from_slice(&tail[..n as usize]);
    Ok(out)
}

fn scan_windows(png:&[u8],insert:Option<&PlayableMoment>,id:Option<Identity>,out:&mut Vec<u8>)
    ->Result<Option<PlayableMoment>,MomentRefusal>{
    let inject=insert.is_some();
    let save=insert.map_or(0,|m|m.save_bytes.len() as u64);
    let sig=result(port_ffi::fs_png_plan(0,0,0,save,&png[..png.len().min(8)],false).unwrap(),None)?;
    let mut at=sig.size as usize;
    if inject { out.extend_from_slice(&png[..at]); }
    let mut inserted=false;
    while at<png.len() {
        let left=png.len()-at;
        let head=&png[at..at+left.min(8)];
        let req=port_ffi::fs_chunk(head,&[],left as u64,0,inject,inserted).unwrap();
        if req.code!=9 { result(req,None)?; unreachable!(); }
        let end=at+usize::try_from(req.size).unwrap();
        let mut crc=0xffff_ffff;
        for window in png[at+4..end-4].chunks(65535) {
            crc=port_ffi::fs_crc_more(crc,window).unwrap();
        }
        let action=result(port_ffi::fs_chunk(head,&png[end-4..end],left as u64,crc,inject,inserted).unwrap(),None)?;
        match action.at {
            0=>{},
            1=>{at=end;continue},
            2=>{
                let m=insert.unwrap();
                let bytes=write(|dst|port_ffi::fs_prefix(0,0,&m.save_bytes,m.identity.logic,m.identity.content,m.tick.0,false,dst).unwrap())?;
                out.extend_from_slice(&bytes);
                inserted=true;
            }
            3=>{
                let want=id.unwrap_or_default();
                let data=&png[at+8..end-4];
                let r=result(port_ffi::fs_payload(data,id.is_some(),want.logic,want.content).unwrap(),id)?;
                return Ok(Some(PlayableMoment{identity:Identity{logic:r.logic,content:r.content},
                    tick:Tick(r.tick),save_bytes:data[r.at as usize..].to_vec()}));
            }
            _=>unreachable!()
        }
        if inject {out.extend_from_slice(&png[at..end]);}
        at=end;
    }
    result(port_ffi::fs_end(inject,inserted).unwrap(),None)?;
    Ok(None)
}
