fn links()->u32 { k::ks_style_grid_link(0).unwrap() }

fn grid_text(id:StyleId,v:&StyleValue)->Result<String,StyleValueError>{
    let mut raw=k::KsStyleValue::default();
    let mut bytes:&[u8]=&[];
    match v {
        StyleValue::Number(x)=>raw.bits=x.to_bits(),
        StyleValue::Text(s)=>{raw.tag=1;bytes=s.as_bytes();}
        StyleValue::Percent(x)=>{raw.tag=2;raw.bits=x.to_bits();}
        StyleValue::Auto=>raw.tag=3,
        StyleValue::Vec2(x,y)=>{raw.tag=4;raw.xBits=x.to_bits();raw.yBits=y.to_bits();}
    }
    let mut dst=vec![0;bytes.len().max(400)];
    let n=k::ks_grid_input(id as u32,&raw,bytes,&mut dst).unwrap();
    if n==u64::MAX{return Err(StyleValueError::WrongKind{style:id,expected:"text"});}
    dst.truncate(n as usize);
    Ok(String::from_utf8(dst).unwrap())
}
pub(super) fn set_dynamic(style:&mut StyleProps,id:StyleId,value:&StyleValue)->Result<(),StyleValueError>{
    let err=StyleValueError::UnknownEnumValue{style:id};
    match k::ks_grid_route(links(),id as u32).unwrap() {
        1=>style.grid_auto_flow=check_auto_flow(&grid_text(id,value)?).ok_or(err)?,
        op @ (2|3)=>{
            let t=GridTracks::check(&grid_text(id,value)?,false)
                .ok_or(StyleValueError::BadGridTracks{style:id})?;
            if op==2 {style.rare.grid_template_columns=t} else {style.rare.grid_template_rows=t}
        }
        op @ (4|5)=>{
            let p=GridPlacement::check(&grid_text(id,value)?)
                .ok_or(StyleValueError::BadGridPlacement{style:id})?;
            if op==4 {style.rare.grid_column=p} else {style.rare.grid_row=p}
        }
        6=>style.justify_items=check_justify_items(&grid_text(id,value)?).ok_or(err)?,
        _=>return Err(StyleValueError::Unsupported{style:id}),
    }
    Ok(())
}

pub(super) fn decode(style:&mut StyleProps,mask:StyleMask,reader:&mut Reader<'_>)->Result<(),DecodeError>{
    let mut start=0;
    loop {
        let input=reader.clone().bytes(reader.remaining().min(u32::MAX as usize))?;
        let f=k::ks_grid_read_field(mask.words[0],start,input).unwrap();
        let consumed=reader.bytes(f.consumed as usize)?;
        match f.status {
            1=>return Err(DecodeError::Truncated{needed:f.value as usize,available:reader.remaining()}),
            2=>return Err(DecodeError::StringTooLong(f.value)),
            3=>return Err(DecodeError::InvalidUtf8),
            4=>return Err(DecodeError::UnknownEnumValue{style:if f.id==36 {StyleId::GridAutoFlow} else {StyleId::JustifyItems},value:f.value as u8}),
            5=>{
                let t=GridTracks::parse_wire(std::str::from_utf8(&consumed[4..]).unwrap()).ok_or(DecodeError::InvalidGridTrack)?;
                if f.id==37 {style.rare.grid_template_columns=t} else {style.rare.grid_template_rows=t}
            }
            6=>{
                let p=GridPlacement::parse(std::str::from_utf8(&consumed[4..]).unwrap()).ok_or(DecodeError::InvalidGridSpan)?;
                if f.id==39 {style.rare.grid_column=p} else {style.rare.grid_row=p}
            }
            0 if f.id==42=>return Ok(()),
            0 if f.id==36=>style.grid_auto_flow=GridAutoFlow::from_wire(f.value as u8).unwrap(),
            0 if f.id==41=>style.justify_items=JustifyItems::from_wire(f.value as u8).unwrap(),
            _=>return Err(DecodeError::InvalidGridTrack)
        }
        start=f.id+1;
    }
}

pub(super) fn encode(style:&StyleProps,mask:StyleMask,writer:&mut Writer){
    let mut op=0;
    loop {
        let start=op+36;
        op=k::ks_grid_advance(links(),mask.words[0],op).unwrap();
        let owned;
        let (value,text)=match op {
            1=>(style.grid_auto_flow as u32,""),
            2=>(0,style.rare.grid_template_columns.css()),
            3=>(0,style.rare.grid_template_rows.css()),
            4=>{owned=style.rare.grid_column.css();(0,owned.as_str())}
            5=>{owned=style.rare.grid_row.css();(0,owned.as_str())}
            6=>(style.justify_items as u32,""),
            _=>return,
        };
        let mut buf=vec![0;(text.len()+4).min(16777220)];
        let field=k::ks_grid_write_field(mask.words[0],start,value,text.as_bytes(),&mut buf).unwrap();
        assert!(matches!(field.status,0|8));
        writer.bytes(&buf[..field.consumed as usize]);
        if field.status==8 {writer.bytes(&text.as_bytes()[..field.value as usize]);}
    }
}
