fn name<'a>(t:&[u32],text:&'a[u8],p:u32)->&'a str{
    let i=p as usize;
    std::str::from_utf8(&text[t[i+4]as usize..t[i+5]as usize]).unwrap()
}

fn sprite_reason(code:u32,name:&str,s:&[u32])->String{
    let write=|dst:&mut[u8]|ab_bridge::ab_sprite_text(code,name.as_bytes(),s,dst).unwrap()as usize;
    let mut dst=vec![0;write(&mut [])];
    let n=write(&mut dst);
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}

fn why(t:&[u32],text:&[u8],s:&[u32],code:u32)->String{
    sprite_reason(code,name(t,text,s[4]),s)
}

pub(super) fn read(json:&[u8],png:&[u8],seeds:Seeds)->Result<Sheet,String>{
    let Json(t,text)=gltf_json::parse(json)?;
    let mut s=[0;14];
    let req=ab_bridge::ab_sheet_read(&t,&text,0,0,true,&mut s,&mut [],&mut [],&mut [],&mut []).unwrap();
    if req!=250{return Err(why(&t,&text,&s,req));}
    let [w,h]=crate::png::size(png,seeds)?;
    let (n,m)=(s[0]as usize,s[1]as usize);
    let mut data=vec![0;n*17];
    let mut list=vec![0;m*4];
    let code=ab_bridge::ab_sheet_read(&t,&text,w,h,false,&mut s,&mut data,&mut list,
        &mut vec![0;3*n],&mut vec![0;2*n.max(m)]).unwrap();
    if code!=0{return Err(why(&t,&text,&s,code));}
    let mut sheet=Sheet{frames:vec![],rects:vec![],tags:vec![],hitbox:(s[2]&2!=0).then(Vec::new),lift:(s[2]&4!=0).then(Vec::new)};
    for f in data.chunks_exact(17){
        let name=name(&t,&text,f[0]);
        sheet.frames.push(Frame{name:name.into(),duration:f[1],cell:0,size:[f[2],f[3]],pivot:[f[4]as i32,f[5]as i32]});
        sheet.rects.push((name.into(),[f[6],f[7],f[8],f[9]],[f[10]as i32,f[11]as i32]));
        if let Some(hit)=&mut sheet.hitbox{hit.push(std::array::from_fn(|j|f[12+j]as i32));}
        if let Some(lift)=&mut sheet.lift{lift.push(f[16]as i32);}
    }
    for row in list.chunks_exact(4){
        use Direction::*;
        sheet.tags.push(Tag{name:name(&t,&text,row[0]).into(),from:row[1]as usize,to:row[2]as usize,
            direction:[Forward,Reverse,PingPong,PingPongReverse][row[3]as usize]});
    }
    Ok(sheet)
}
