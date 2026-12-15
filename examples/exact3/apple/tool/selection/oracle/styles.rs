// Keep typed binding identity, write flag and per-node ranges. Inspect
// the complete u8 kernel catalogue including the first unknown style.
fn style_record(p:&Plan) {
    let v=views::project(p);
    println!("{}",json!({"nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"styles":{
        "authored_native_hints":authored_native_hints(p),
        "appearance":selection::appearance(p),
        "emits_paint":emits_paint(p),
        "colour_scopes":selection::colour_scopes(p),
        "scroll_indicators":selection::scroll_indicators(p),
        "snap":selection::snap(p),
        "visual_effects":selection::visual_effects(p),
        "appearance_effects":selection::appearance_effects(p),
        "requires_label_breaks":selection::requires_label_breaks(p),
        "text_styles":selection::text_styles(p),
        "typography":selection::typography(p)
    }}));
}

fn style_cases(bound:&Plan) {
    let mut p=bound.clone();
    let mut node=bound.nodes.get(0).unwrap();
    node.bindings.start=0;
    node.bindings.len=1;
    *p.nodes.to_mut()=vec![node];
    let mut b=bound.bindings.get(0).unwrap();
    b.kind=BindingKind::Style;
    b.written=false;
    for bit in (0..=256).chain([65535]) {
        b.id=bit;
        *p.bindings.to_mut()=vec![b];
        style_record(&p);
    }
    b.kind=BindingKind::Prop;
    for id in [0,1,2,3,30,38,39,40,45,48,56,57,58,59,61,62,63,64,69,80,81,82,85,127,141,145,178,
               192,201,205,229,230,231,251,252,253,264,265,266,313,314,315,316,317,65535] {
        b.id=id;
        *p.bindings.to_mut()=vec![b];
        style_record(&p);
    }
    let heading=exact_plan::BindingsRow {id:30,..b};
    b.kind=BindingKind::Style;
    for id in [64,65,69,60,68,178] {
        b.id=id;
        for written in [false,true] {
            b.written=written;
            *p.bindings.to_mut()=vec![b,heading];
            *p.nodes.to_mut()=vec![node];
            p.nodes.to_mut()[0].bindings.len=2;
            style_record(&p);
            p.bindings.to_mut().swap(0,1);
            style_record(&p);
            let mut other=node;
            other.bindings.start=1;
            *p.nodes.to_mut()=vec![node,other];
            style_record(&p);
            *p.nodes.to_mut()=vec![node];
            style_record(&p);
        }
    }
    for kind in [BindingKind::Prop,BindingKind::Style] {
        b.kind=kind;
        b.id=0;
        for id in [2,30,43,48,58,64,80,82,85,141,178,205,265] {
            let mut rows=vec![b;12];
            rows[11].id=id;
            *p.bindings.to_mut()=rows;
            node.bindings.start=11;
            *p.nodes.to_mut()=vec![node;32];
            style_record(&p);
        }
    }
    p.nodes.to_mut().clear();
    p.bindings.to_mut().clear();
    style_record(&p);
}
