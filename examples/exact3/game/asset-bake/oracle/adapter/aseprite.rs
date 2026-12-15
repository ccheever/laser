fn name<'a>(t:&[u32],text:&'a[u8],p:u32)->&'a str{
    let i=p as usize;
    std::str::from_utf8(&text[t[i+4]as usize..t[i+5]as usize]).unwrap()
}

fn why(t:&[u32],text:&[u8],s:&[u32],code:u32)->String{
    let n=name(t,text,s[4]);
    let [i,a,b]=[s[3],s[5],s[6]];
    let unsigned="expected a bounded unsigned integer";
    let msg=match code {
        1=>"expected an array".into(),
        2=>"invalid frame count".into(),
        3=>"exported sheet size differs from the PNG".into(),
        4..=7=>format!("{}: {unsigned}",["w","h","x","y"][(code-4)as usize]),
        8=>format!("rectangle ({}, {}, {}, {}) outside {} by {}",s[8],s[9],s[10],s[11],s[12],s[13]),
        9=>"expected a signed pixel coordinate".into(),
        10=>"pixel coordinate exceeds i32".into(),
        11=>"expected a boolean".into(),
        12=>"export the sheet without rotated cels".into(),
        13=>format!("duration: {unsigned}"),
        14=>"zero duration".into(),
        15=>"trimmed width or height differs from its atlas rectangle".into(),
        16=>"expected text".into(),
        17=>unsigned.into(),
        18=>format!("slice {n}: invalid or duplicate frame {a}"),
        19=>format!("duplicate slice {n}"),
        20=>format!("frame {i} filename: expected text"),
        21=>format!("frame {i}: empty or duplicate filename {n:?}"),
        22=>format!("tag {n:?} from: {unsigned}"),
        23=>format!("tag {n:?} to: {unsigned}"),
        24=>format!("tag {n:?}: invalid name or frame range {a}..{b}"),
        25=>format!("tag {n:?} direction: expected text"),
        26=>format!("tag {n}: invalid direction"),
        _=>unreachable!(),
    };
    if s[7]==1{format!("frame {i} ({n}): {msg}")}else{msg}
}

pub(super) fn read(json:&[u8],png:&[u8],seeds:Seeds)->Result<Sheet,String>{
    let Json::Document(_,t,text)=gltf_json::parse(json)? else{unreachable!()};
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
