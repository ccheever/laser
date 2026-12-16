// These are function bodies. Each marker names an existing declaration.
// @separator_role
    let tag=properties.owned(exact_core::scene_delta::StringProperty::SemanticTag).ok().flatten().unwrap_or_default();
    fields_bindings::ce_separator_role(cfg!(exact_host_appkit),kind==exact_scene::Kind::Box,tag.as_bytes())
        .unwrap().then_some(exact_scene::Role::Separator as u32)
// @uses_reorder
    uses.keys().any(|k|fields_bindings::ce_uses_reorder(k.as_bytes()).unwrap())
// @uses_pointer
    uses.keys().any(|k|fields_bindings::ce_uses_pointer(k.as_bytes()).unwrap())
// @keyboard_hints
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let rank=match carried.get(PropId::TabIndex as u16) { Some(Value::Int(n))=>Some(*n),_=>None };
    let retain=matches!(carried.get(PropId::RetainFocus as u16),Some(Value::Bool(true)));
    let policy=match carried.get(PropId::ReturnPresses as u16) {
        Some(Value::Str(s))=>s.try_string().unwrap_or_default(),_=>String::new()
    };
    let flags=fields_bindings::ce_keyboard_hints(rank.is_some(),retain,policy.as_bytes()).unwrap();
    if flags!=0 {crate::publication::side(sides,exact_scene::KeyboardHints::new(node,flags,rank.unwrap_or_default()));}
// @pointer_target
    use exact_plan::{BindingKind,EventKind,NodesId,Opcode,StrId};
    let mut events=Vec::new();
    let mut cursor=[0;4];
    if site.declaration!=exact_core_plan::lists::VIEW {
        let item=plan.node(NodesId(site.declaration));
        events.extend(item.handlers.iter().map(|id|plan.handler(id).event as u32));
        for id in item.bindings.iter(){
            let b=plan.binding(id);
            let token=fields_bindings::ce_fields_binding(false,b.kind==BindingKind::Style,b.id as u32,
                u32::MAX,u32::MAX,u32::MAX,exact_schema::StyleId::Cursor as u32,plan.code(b.expr),
                Opcode::Str as u8,Opcode::Return as u8).unwrap();
            assert_eq!(fields_bindings::ce_fields_bind_step(token,&[],&mut cursor).unwrap(),0);
        }
    }
    let text=cursor[3].checked_sub(1).map_or("",|id|plan.str(StrId(id as u32)));
    let handle=if cursor[3]==0 {0} else {1+u32::from(!text.is_empty())};
    let mut r=[0;4];
    if fields_bindings::ce_pointer_target(site.declaration,&events,EventKind::Pointerdown as u32,
        EventKind::Pointermove as u32,EventKind::Pointerup as u32,&[handle],&mut r).unwrap()==0 {
        crate::publication::insert(sides,exact_scene::PointerTarget::new(node,r[0],r[1],r[2]),
            if r[3]==0 {String::new()} else {text.into()});
    }
// @publish_refresh
        use exact_core::scene_delta::columns::Value;
        let scroll=kind==exact_scene::Kind::Scroll;
        let mut events=Vec::new();
        if self.refresh && scroll && declaration!=exact_core_plan::lists::VIEW {
            let item=self.plan.node(exact_plan::NodesId(declaration));
            events.extend(item.handlers.iter().map(|id|self.plan.handler(id).event as u32));
        }
        let held=properties.carried();
        let prop=held.as_ref().and_then(|s|s.get(exact_core_plan::vocab::PropId::Refreshing as u16));
        let flags=fields_bindings::ce_publish_refresh(self.refresh,scroll,declaration,&events,
            exact_plan::EventKind::Refresh as u32,prop.is_some(),matches!(prop,Some(Value::Bool(true)))).unwrap();
        if let Ok(flags)=u32::try_from(flags){crate::publication::side(sides,exact_scene::Refresh::new(node,flags));}
// @form_control_row
    use exact_core::scene_delta::{columns::Value,StringProperty};
    use exact_core_plan::vocab::PropId;
    use exact_scene::Kind;
    let set=properties.carried();
    let text=|id:PropId|match set.as_ref().and_then(|s|s.get(id as u16)){
        Some(Value::Str(s))=>s.try_string().unwrap_or_default(), _=>String::new()
    };
    let checked=matches!(set.as_ref().and_then(|s|s.get(PropId::Checked as u16)),Some(Value::Bool(true)));
    let value=properties.owned(StringProperty::Value).ok().flatten().unwrap_or_default();
    #[cfg(any(not(exact_core_product),exact_date_input))]
    let (date,time)=(Kind::Date as u32,Kind::Time as u32);
    #[cfg(all(exact_core_product,not(exact_date_input)))]
    let (date,time)=(u32::MAX,u32::MAX);
    let (lo,hi,step)=range_bounds_from_props(properties);
    let mut state=[authored_state.0,authored_state.1];
    let mut r=[0;5];
    let status=fields_bindings::ce_form_control_row(kind as u32,Kind::Checkbox as u32,Kind::Switch as u32,
        date,time,Kind::Range as u32,checked,text(PropId::AccessibilityChecked).as_bytes(),
        text(PropId::Min).as_bytes(),text(PropId::Max).as_bytes(),value.as_bytes(),
        &[lo.to_bits(),hi.to_bits(),step.unwrap_or_default().to_bits()],&mut state,&mut r).unwrap();
    if status!=0 {return None}
    *authored_state=(state[0],state[1]);
    let [_,v,a,b,c]=r.map(f32::from_bits);
    Some(exact_scene::FormControl::new(node,r[0],v,a,b,c))
// @material_row
    use exact_core::scene_delta::columns::Value;
    use exact_core::style_ir::{Display,FlexDirection,StyleValue};
    use exact_core_plan::vocab::PropId;
    let held=properties.carried();
    let get=|id:PropId|held.as_ref().and_then(|s|s.get(id as u16));
    let text=|id|match get(id){Some(Value::Str(s))=>s.try_string().unwrap_or_default(),_=>String::new()};
    let (tag,bits)=match get(PropId::GlassGroup){
        Some(Value::Int(n))=>(2,*n as u64),Some(Value::Float(b))=>(3,*b),_=>(0,0)
    };
    let interactive=match get(PropId::GlassInteractive){Some(Value::Bool(b))=>1+u32::from(*b),_=>0};
    let gap=|g|match g{StyleValue::Length(x)=>(1,x as u32),StyleValue::Points(b)=>(2,b),_=>(0,0)};
    let (display,dir,(a,x),(b,y))=computed_style.map_or((0,0,(0,0),(0,0)),|s|(
        match s.display {Display::Flex=>1,Display::Grid=>3,_=>0},
        u32::from(s.flex_direction==FlexDirection::Column),gap(s.gap[0]),gap(s.gap[1])));
    let mut r=[0;9];
    if fields_bindings::ce_material_row(node,text(PropId::BackgroundMaterial).as_bytes(),
        text(PropId::ButtonStyle).as_bytes(),kind==exact_scene::Kind::Button,tag,bits,
        display,dir,a|(b<<2)|fields_zero::grid(),x,y,interactive,glass_tint.as_ref().map_or(&[][..],|t|&t[..]),&mut r).unwrap()!=0 {return None}
    Some(exact_scene::Material::new(r[0],r[1],r[2],f32::from_bits(r[3]),r[4],r[5],r[6],r[7],r[8]))
// @scroll_edge_row
    let p=paint?;
    let mut r=[0;5];
    if fields_bindings::ce_scroll_edge_row(node,p.scroll_edge_effect.into(),p.scroll_edge_hidden.into(),&mut r).unwrap()!=0 {return None}
    Some(exact_scene::ScrollEdge::new(r[0],r[1],r[2],r[3],r[4]))
// @press_feedback_row
    let p=paint?;
    let (a,m,s,c)=(p.press_opacity_to,p.press_opacity,p.press_scale,p.press_background_color);
    let present=u32::from(a.is_some())|(u32::from(m.is_some())<<1)|(u32::from(s.is_some())<<2)|(u32::from(c.is_some())<<3);
    let [l,d]=c.unwrap_or_default();
    let [x,y,z]=[a,m,s].map(|v|v.unwrap_or_default().to_bits());
    let mut r=[0;6];
    if fields_bindings::ce_press_feedback_row(node,present,x,y,z,l,d,&mut r).unwrap()!=0 {return None}
    Some(exact_scene::PressFeedback::new(r[0],f32::from_bits(r[1]),f32::from_bits(r[2]),r[3],r[4],r[5]))
// @transform_row
    let [x,y]=paint.and_then(|p|p.translate).unwrap_or_default();
    let [xp,yp]=paint.and_then(|p|p.translate_percent).unwrap_or_default();
    let z=paint.and_then(|p|p.translate_z).unwrap_or_default();
    let scale=paint.and_then(|p|p.scale);
    let origin=paint.and_then(|p|p.scale_origin);
    let [ox,oy]=origin.unwrap_or_default();
    let skip=paint.map(|p|p.skip_transition).unwrap_or_default();
    let present=u32::from(scale.is_some())|(u32::from(origin.is_some())<<1)|(u32::from(policy.rotation.is_some())<<2)
        |(u32::from(skip[0])<<3)|(u32::from(skip[1])<<4)|(u32::from(policy.target)<<5);
    let ([a,b,c],angle)=policy.rotation.unwrap_or_default();
    let timings=[Default::default(),policy.timing[0],policy.timing[1],policy.timing[2],policy.timing[3],policy.layout,policy.background];
    let mut r=[0;20];
    if fields_bindings::ce_transform_row(node,present,&[x,y,xp,yp,z,scale.unwrap_or_default(),ox,oy].map(f32::to_bits),
        &[angle.to_bits(),a.to_bits(),b.to_bits(),c.to_bits(),policy.continuous.into(),policy.touch,
        policy.transitions,1,2,3,4,5,6],&mut r).unwrap()!=0 {return None}
    let v=r.map(f32::from_bits);
    let t=|i:usize|timings[r[i] as usize];
    Some(exact_scene::Transform::new(r[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7],v[8],v[9],v[10],
        r[11],r[12],r[13],t(14),t(15),t(16),t(17),t(18),t(19)))
// @box_shadow_row
    use exact_core_plan::paint::{ShadowColour,ShadowLayer};
    let p=paint?;
    let pack=|layers:&[ShadowLayer]|layers.iter().flat_map(|s|{
        let [x,y,b,d]=s.geometry;
        let (tag,l,r)=match s.colour{ShadowColour::Fixed(c)=>(0,c,0),ShadowColour::Pair([a,b])=>(1,a,b)};
        [u32::from(s.inset),x,y,b,d,tag,l,r]
    }).collect::<Vec<_>>();
    let mut dst=[0;280];
    let n=fields_bindings::ce_fields_shadow_list(p.owned_shadows.is_some(),&pack(p.shadows),
        &pack(p.owned_shadows.as_ref().map_or(&[],|s|s.layers())),&mut dst).unwrap();
    if n<=0 {return None}
    Some((exact_scene::BoxShadow::new(node),String::from_utf8(dst[..n as usize].to_vec()).unwrap()))
// @keyframe_anim_row
    use exact_core_plan::paint::AnimEasing;
    let Some(p)=paint else {return Ok(None)};
    let easing=|e|match e{
        AnimEasing::Linear=>[0;5],AnimEasing::Ease=>[1,0,0,0,0],AnimEasing::EaseIn=>[2,0,0,0,0],
        AnimEasing::EaseOut=>[3,0,0,0,0],AnimEasing::EaseInOut=>[4,0,0,0,0],
        AnimEasing::CubicBezier([x,y,u,v])=>[5,x,y,u,v]
    };
    let owned=u32::from(p.owned_enter_anims.is_some())|(u32::from(p.owned_exit_anims.is_some())<<1);
    let mut lists=Vec::new();
    let mut entries=Vec::new();
    let mut stops=Vec::new();
    let mut names=Vec::new();
    let n=|v:usize|u32::try_from(v).unwrap();
    for list in [p.enter_anims,p.exit_anims,p.owned_enter_anims.as_ref().map_or(&[][..],|l|l.entries()),
        p.owned_exit_anims.as_ref().map_or(&[][..],|l|l.entries())] {
        lists.extend([n(entries.len()/16),n(list.len())]);
        for e in list {
            entries.extend([n(names.len()),n(e.name.len()),e.duration_ms,e.delay_ms,e.iterations,
                e.infinite.into(),e.paused.into(),e.direction.into(),e.fill_mode.into()]);
            names.extend_from_slice(e.name.as_bytes());
            entries.extend(easing(e.easing));
            entries.extend([n(stops.len()/20),n(e.stops.len())]);
            for s in e.stops.iter(){
                stops.push(s.offset);
                let mut words=s.easing.map(easing).unwrap_or_default();
                words[0]+=u32::from(s.easing.is_some());
                stops.extend(words);
                stops.extend([s.opacity.is_some(),s.translate.is_some(),s.scale.is_some(),
                    s.rotate.is_some(),s.background.is_some()].map(u32::from));
                stops.push(s.opacity.unwrap_or_default());
                stops.extend(s.translate.unwrap_or_default());
                stops.push(s.scale.unwrap_or_default());
                stops.push(s.rotate.unwrap_or_default());
                stops.extend(s.background.unwrap_or_default());
            }
        }
    }
    let mut doc=vec![0;8+names.len()+4*(entries.len()+stops.len())];
    let used=fields_bindings::ce_fields_motion_document(owned,&lists,&entries,&stops,&names,&mut doc).unwrap();
    doc.truncate(usize::try_from(used).unwrap());
    let mut work=vec![0;128+doc.len()];
    let mut dst=vec![0;256+2*doc.len()];
    let mut row=[0;2];
    let len=fields_bindings::ce_keyframe_anim_row(node,&doc,&mut work,&mut dst,&mut row).unwrap();
    if len==0 {return Ok(None)}
    assert_ne!(len,-1);
    if len<0 {return Err(String::from_utf8(dst[..(-len-2) as usize].to_vec()).unwrap())}
    Ok(Some((exact_scene::KeyframeAnim::new(row[0],row[1]),String::from_utf8(dst[..len as usize].to_vec()).unwrap())))
