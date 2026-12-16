let StyleValue::Text(text)=value else{return Ok((None,None))};
    let mut route=laser_style::ks_len_route(id.bit(),text.as_bytes(),false).unwrap();
    if route==5{
        if let Some(expr)=super::calc::font_length(text,id){
            let literal=match expr.node(){
                Some(super::calc::Node::Value(n,super::calc::Unit::Px))=>Some(*n),
                _=>None,
            };
            let bits=laser_style::ks_len_font(literal.is_some(),literal.unwrap_or_default()).unwrap();
            if bits!=u32::MAX{return Ok((None,Some(pixels(id,f32::from_bits(bits)))))}
            let retained=(Unit::FontMath(expr),1.);
            let converted=provisional(id,&retained);
            return Ok((Some(retained),Some(converted)));
        }
        route=laser_style::ks_len_route(id.bit(),text.as_bytes(),true).unwrap();
    }
    if route==0{return Ok((None,None))}
    if route==4{return Ok((None,unitless_zero(id,value)))}
    let rel=of(id,value)?;
    let converted=match laser_style::ks_len_finish(route,rel.is_some()).unwrap(){
        1=>Some(provisional(id,rel.as_ref().unwrap())),
        2=>super::cells::of(id,value)?,
        3=>pixels_text(id,value)?,
        _=>None
    };
    Ok((rel,converted))
