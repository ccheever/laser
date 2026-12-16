pub fn set_grid_dynamic(style:&mut StyleProps,id:StyleId,value:&StyleValue)->Result<(),StyleValueError>{
    use StyleValueError::*;
    let command=laser_style::ks_rows_grid_input(id.bit(),false,&[],&mut []).unwrap();
    match command{
        0=>return Err(Unsupported{style:id}),
        1=>{
            let text=value.text(id)?;
            let n=laser_style::ks_rows_grid_input(id.bit(),true,text.as_bytes(),&mut vec![0;text.len()*3+3]).unwrap();
            let wire=n.checked_sub(256).ok_or(UnknownEnumValue{style:id})? as u8;
            match id{
                StyleId::GridAutoFlow=>style.grid_auto_flow=GridAutoFlow::from_wire(wire).unwrap(),
                StyleId::JustifyItems=>style.justify_items=JustifyItems::from_wire(wire).unwrap(),
                _=>unreachable!()
            }
        }
        2=>{
            let tracks=GridTracks::parse(&value.css_text(id)?).ok_or(BadGridTracks{style:id})?;
            match id{
                StyleId::GridTemplateColumns=>style.rare.grid_template_columns=tracks,
                StyleId::GridTemplateRows=>style.rare.grid_template_rows=tracks,
                _=>unreachable!()
            }
        }
        3=>{
            let placement=GridPlacement::parse(&value.css_text(id)?).ok_or(BadGridPlacement{style:id})?;
            match id{
                StyleId::GridColumn=>style.rare.grid_column=placement,
                StyleId::GridRow=>style.rare.grid_row=placement,
                _=>unreachable!()
            }
        }
        _=>unreachable!()
    }
    Ok(())
}

pub fn decode_grid_rows(style:&mut StyleProps,mask:StyleMask,reader:&mut crate::wire::codec::Reader<'_>)->Result<(),crate::error::DecodeError>{
    use crate::error::DecodeError::*;
    let mut start=0;
    loop{
        let field=laser_style::ks_rows_grid_read(mask.words[0],start,reader.rows_input()).unwrap();
        if field.id==42{return Ok(())}
        let id=StyleId::from_bit(field.id).unwrap();
        let data=reader.bytes(field.consumed as usize)?;
        let text=||std::str::from_utf8(&data[4..]).unwrap();
        match field.status {
            1=>return Err(Truncated{needed:field.value as usize,available:reader.remaining()}),
            2=>return Err(StringTooLong(field.value)),
            3=>return Err(InvalidUtf8),
            4=>return Err(UnknownEnumValue{style:id,value:field.value as u8}),
            0|5|6=>match id {
                StyleId::GridAutoFlow=>style.grid_auto_flow=GridAutoFlow::from_wire(field.value as u8).unwrap(),
                StyleId::JustifyItems=>style.justify_items=JustifyItems::from_wire(field.value as u8).unwrap(),
                StyleId::GridTemplateColumns=>style.rare.grid_template_columns=GridTracks::parse_wire(text()).ok_or(InvalidGridTrack)?,
                StyleId::GridTemplateRows=>style.rare.grid_template_rows=GridTracks::parse_wire(text()).ok_or(InvalidGridTrack)?,
                StyleId::GridColumn=>style.rare.grid_column=GridPlacement::parse(text()).ok_or(InvalidGridSpan)?,
                StyleId::GridRow=>style.rare.grid_row=GridPlacement::parse(text()).ok_or(InvalidGridSpan)?,
                _=>unreachable!(),
            },
            _=>unreachable!()
        }
        start=field.id+1;
    }
}

pub fn encode_grid_rows(style:&StyleProps,mask:StyleMask,writer:&mut crate::wire::codec::Writer){
    let mut start=0;
    loop{
        let id=laser_style::ks_rows_grid_write(mask.words[0],start,0,false,&[],&mut []).unwrap().id;
        if id==42{return}
        let (value,text):(u32,Cow<'_,str>)=match StyleId::from_bit(id).unwrap(){
            StyleId::GridAutoFlow=>(style.grid_auto_flow as u32,"".into()),
            StyleId::JustifyItems=>(style.justify_items as u32,"".into()),
            StyleId::GridTemplateColumns=>(0,style.rare.grid_template_columns.css().into()),
            StyleId::GridTemplateRows=>(0,style.rare.grid_template_rows.css().into()),
            StyleId::GridColumn=>(0,style.rare.grid_column.css().into()),
            StyleId::GridRow=>(0,style.rare.grid_row.css().into()),
            _=>unreachable!()
        };
        let mut buf=vec![0;4+text.len().min(16777216)];
        let field=laser_style::ks_rows_grid_write(mask.words[0],start,value,true,text.as_bytes(),&mut buf).unwrap();
        assert!(matches!(field.status,0|7));
        writer.bytes(&buf[..field.consumed as usize]);
        if field.status==7{writer.bytes(text.as_bytes())}
        start=field.id+1
    }
}
