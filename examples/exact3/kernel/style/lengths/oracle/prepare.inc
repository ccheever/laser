let StyleValue::Text(text)=value else{return Ok((None,None))};
    let mut route=laser_style::ks_len_route(id.bit(),text.as_bytes(),false).unwrap();
    if route==5{
        if let Some(expr)=super::calc::font_length(text,id){
            if let Some(super::calc::Node::Value(n,super::calc::Unit::Px))=expr.node(){
                return Ok((None,Some(pixels(id,super::calc::narrow(*n).max(0.)))));
            }
            let retained=(Unit::FontMath(expr),1.);
            let converted=provisional(id,&retained);
            return Ok((Some(retained),Some(converted)));
        }
        route=laser_style::ks_len_route(id.bit(),text.as_bytes(),true).unwrap();
    }
    if route==0{return Ok((None,None))}
    if route==4{return Ok((None,unitless_zero(id,value)))}
    let rel=of(id,value)?;
    let converted=match &rel{
        Some(pair)=>Some(provisional(id,pair)),
        None if route==2=>super::cells::of(id,value)?,
        None if route==3=>pixels_text(id,value)?,
        _=>None
    };
    Ok((rel,converted))
