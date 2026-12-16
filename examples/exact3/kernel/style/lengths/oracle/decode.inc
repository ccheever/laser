let mut state=[u32::MAX;3];
    let mut font=None;
    loop {
        let bytes=r.clone().bytes(r.remaining().min(10))?;
        let mut d=[0;6];
        let status=laser_style::ks_len_advance(bytes,&style.mask.words,font.is_some(),&mut state,&mut d).unwrap();
        r.bytes(d[0] as usize)?;
        match status {
            0=>return Err(DecodeError::InvalidRelativeLength),
            4=>return Err(crate::ln::failure(d[5],r.remaining())),
            1=>continue,
            2=>{
                let id=StyleId::from_bit(d[1]).unwrap();
                let unit=font.take().unwrap_or_else(||crate::ln::unit(d[2],d[3]));
                style.relative.put(id,Some((unit,f32::from_bits(d[4]))));
            }
            3=>{
                let id=StyleId::from_bit(d[1]).unwrap();
                let expression=crate::style::Comparison::decode_font(r,id)?;
                crate::ln::register(&expression);
                font=Some(Unit::FontMath(expression));
            }
            6=>return Ok(()),
            _=>unreachable!(),
        }
    }
