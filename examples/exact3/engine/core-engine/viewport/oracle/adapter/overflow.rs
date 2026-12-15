    use super::publication::side;
    use exact_core::scene_delta::columns::Value;
    let scrolls=item.flags&exact_scene::flag::SCROLLS!=0;
    let children=!host.children.is_empty();
    let native=cfg!(exact_native) && item.kind==Kind::NativeView as u32;
    let mut mode=0;
    let inputs=k::ce_viewport_overflow_inputs(scrolls,clips,children,const { SELECT & exact_core_plan::CARRIED != 0 }).unwrap();
    if inputs&1!=0 {
        let props=host.row.properties.carried();
        if let Some(Value::Str(v))=props.as_ref().and_then(|p|p.get(exact_core_plan::vocab::PropId::KeyboardDismissMode as u16)){
            mode=v.with_str(|s|k::ce_viewport_dismissal(s.as_bytes()).unwrap());
        }
    }
    let mut port=extended.map_or_else(Default::default,|e|e.border).widths;
    let mut travel=(0.,0.);
    if inputs&2!=0 {
        if let Some(l)=host.row.layout {
            let p=l.scroll_port(extended);
            port=[p.left,p.top,p.width,p.height].map(f32::to_bits);
            travel=(p.horizontal_maximum,p.maximum);
        }
    }
    let mut dst=[0;7];
    let mask=k::ce_publish_overflow(scrolls,children,native,clips,host.row.layout.is_some(),item.width.to_bits(),item.height.to_bits(),
        mode,&port,travel.0,travel.1,&mut dst).unwrap();
    if mask==4 {return Err("missing scrollport layout")}
    let v=dst.map(f32::from_bits);
    if mask&1!=0 {side(sides,exact_scene::ClipRect::new(host.node,v[0],v[1],v[2],v[3]));}
    if mask&2!=0 {side(sides,exact_scene::ScrollExtent::new(host.node,v[4],v[5],dst[6] as _));}
    Ok(())
