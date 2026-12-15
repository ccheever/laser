let mut previous=u32::MAX;
    let mut remaining=None;
    loop{
        let bytes=r.clone().bytes(r.remaining().min(10))?;
        let (status,d)=crate::ln::read(bytes,&style.mask.words,remaining.is_none(),previous);
        r.bytes(d[0] as usize)?;
        match status{
            0=>return Err(DecodeError::InvalidRelativeLength),
            4=>return Err(crate::ln::failure(d[5],r.remaining())),
            1=>remaining=Some(d[1]),
            2|3=>{
                let id=StyleId::from_bit(d[1]).unwrap();
                let pair=if status==3{(Unit::FontMath(crate::style::Comparison::decode_font(r,id)?),1.)}
                    else{(crate::ln::unit(d[2],d[3]),f32::from_bits(d[4]))};
                style.relative.put(id,Some(pair));
                previous=d[1];
                remaining=Some(remaining.unwrap()-1);
            }
            _=>unreachable!()
        }
        if remaining==Some(0){return Ok(())}
    }
