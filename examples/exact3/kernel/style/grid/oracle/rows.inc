fn links()->u32 { k::ks_style_grid_link(0).unwrap() }

pub(super) fn set_dynamic(style:&mut StyleProps,id:StyleId,value:&StyleValue)->Result<(),StyleValueError>{
    let err=StyleValueError::UnknownEnumValue{style:id};
    match k::ks_grid_route(links(),id as u32).unwrap() {
        1=>style.grid_auto_flow=check_auto_flow(value.text(id)?).ok_or(err)?,
        op @ (2|3)=>{
            let t=GridTracks::check(&value.css_text(id)?,false)
                .ok_or(StyleValueError::BadGridTracks{style:id})?;
            if op==2 {style.rare.grid_template_columns=t} else {style.rare.grid_template_rows=t}
        }
        op @ (4|5)=>{
            let p=GridPlacement::check(&value.css_text(id)?)
                .ok_or(StyleValueError::BadGridPlacement{style:id})?;
            if op==4 {style.rare.grid_column=p} else {style.rare.grid_row=p}
        }
        6=>style.justify_items=check_justify_items(value.text(id)?).ok_or(err)?,
        _=>return Err(StyleValueError::Unsupported{style:id}),
    }
    Ok(())
}

fn ordinal(reader:&mut Reader<'_>,op:u32,style:StyleId)->Result<u8,DecodeError>{
    let value=reader.u8()?;
    k::ks_grid_enum(op,value.into()).unwrap().checked_sub(1).map(|n|n as u8)
        .ok_or(DecodeError::UnknownEnumValue{style,value})
}

pub(super) fn decode(style:&mut StyleProps,mask:StyleMask,reader:&mut Reader<'_>)->Result<(),DecodeError>{
    let mut op=0;
    loop{
        op=k::ks_grid_next(links(),mask.words[0],op).unwrap();
        match op{
            0=>return Ok(()),
            1=>style.grid_auto_flow=GridAutoFlow::from_wire(ordinal(reader,op,StyleId::GridAutoFlow)?).unwrap(),
            2=>style.rare.grid_template_columns=reader.tracks_for_style()?,
            3=>style.rare.grid_template_rows=reader.tracks_for_style()?,
            4=>style.rare.grid_column=reader.placement_for_style()?,
            5=>style.rare.grid_row=reader.placement_for_style()?,
            6=>style.justify_items=JustifyItems::from_wire(ordinal(reader,op,StyleId::JustifyItems)?).unwrap(),
            _=>return Err(DecodeError::InvalidGridTrack)
        }
    }
}

pub(super) fn encode(style:&StyleProps,mask:StyleMask,writer:&mut Writer){
    let mut op=0;
    loop{
        op=k::ks_grid_next(links(),mask.words[0],op).unwrap();
        match op{
            1=>writer.u8(style.grid_auto_flow as u8),
            2=>writer.tracks(&style.rare.grid_template_columns),
            3=>writer.tracks(&style.rare.grid_template_rows),
            4=>writer.placement(&style.rare.grid_column),
            5=>writer.placement(&style.rare.grid_row),
            6=>writer.u8(style.justify_items as u8),
            _=>return,
        }
    }
}
