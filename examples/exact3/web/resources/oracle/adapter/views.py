"""Transport plan facts and the child drafts at the original call sites."""
def install(body,patch):
    body=patch(body,'        census.input |= (tag == "input"', '        census.editable_button_layout |=', '''
        let features=web_resource_node_features(tag.as_bytes(),(node.node_type==NodeType::Control as u8) as u8,
            (node.node_type==NodeType::Pressable as u8) as u8,
            node.handlers.iter().any(|id|plan.handler(id).event==exact_plan::EventKind::Input) as u8,
            census.edit_scripts.is_some() as u8, census.fragment.is_some() as u8,
            mode::style(plan,&node,StyleId::Appearance).is_some() as u8,node.handlers.len.into()).unwrap();
        census.input |= features&1!=0;
        census.events_multiple |= features&2!=0;
        let pressable=features&4!=0;
        let editable_button=features&8!=0;
''')
    body=patch(body,'                if !(census.development || transactional(plan)) {','            };\n            if captures_row', '''
                use exact_plan::EventKind;
                let turns=census.development || transactional(plan);
                let direct=!turns && (scope.guarded_resource || guarded(plan,None)
                    || crate::mutation::can_cycle_gates(plan) || crate::routes::visit_state(plan)
                    || scope.instances && crate::routes::wrap_direct_handlers(plan,census.development));
                if turns && h.event==EventKind::Input {
                    body=format!("const p{}={};{body}",h.args.len,crate::active::events::arguments(event,1,false)?[0]);
                }
                let control=turns && matches!(h.event,EventKind::Input|EventKind::Change) && !crate::control::admission::outside(plan);
                if control { crate::control::admission::writer(); }
                let key=turns && crate::commands::handles_key(plan,&h);
                let reach=matches!(h.event,EventKind::Reachstart|EventKind::Reachend|EventKind::Hover);
                fields(&[&body,&mode_arg],&[],|v|draft(v[0].len()+96,|dst|web_resource_handler(turns as u8,direct as u8,key as u8,control as u8,
                    reach as u8,captures_row as u8,v[0].as_bytes(),v[1].as_bytes(),dst).unwrap()))?
''').replace('            if captures_row {','            if captures_row && shape.is_some() {')
    body=patch(body,'        let interaction = if let Some(action) = mounted_action','        let event = node','''
        let event_rows=handlers.join(",");
        let interaction=fields(&[&press,mounted_action.as_deref().unwrap_or(""),&event_rows],&[],|v|draft(v[0].len()+v[2].len()+64,|dst|
            web_resource_interaction(node.handlers.len.into(),mounted_action.is_some() as u8,
                v[0].as_bytes(),v[1].as_bytes(),v[2].as_bytes(),dst).unwrap()))?;
''')
    body=patch(body,'        let key = shape.map_or_else(','        let window = window','''
        let key=shape.map_or_else(||id.to_string(),|(_,site)|site.level.to_string());
''')
    body=body.replace('        let draft = "";','')
    body=patch(body,'        let row = format!(\n            "{{tag:', '        let row = match shell_children', '''
        let svg=namespace==crate::projection::nodes::SVG;
        let row=packed(&[tag,&quote(namespace),&key,&attrs.join(","),&content,&interaction,&event,&inert,
            &scroll_frame,&choice,&pins,&pin,&window,&focus,&media,&native_view,split_key.as_deref().unwrap_or("")],|args,dst|web_resource_node(svg as u8,control as u8,
            shape.is_some() as u8,split_key.is_some() as u8,&args,dst).unwrap())?;
''')
    body=patch(body,'            match (region.kind, arms.as_slice()) {','        };\n        if region.kind == RegionKind::Each','''
            let tag=match region.kind {
                RegionKind::When=>0,RegionKind::Each=>1,RegionKind::Match=>2,
            };
            let expr=if tag==1 && arms.len()==1 { key()? } else { String::new() };
            let args=[subject.as_str(),arms.first().map_or("",String::as_str),arms.get(1).map_or("",String::as_str),
                &v,&row,&expr,&id.to_string()];
            let flags=(joined as u32) | ((index.is_some() as u32)<<1) | ((scope.qualified_keys as u32)<<2);
            packed(&args,|args,dst|web_resource_region(tag,arms.len().try_into().unwrap(),flags,&args,dst).unwrap())
                .map_err(|why|if why=="resource ABI -4" {"resource region beyond keyed each and option match".to_string()} else {why})?
''')
    body=patch(body,'    scope.turns = census.development', '    let split = crate::routes::split::active', """
    let args=WebScope{frames:0,shift:0,command_site:0,command_args:0,component_def:0,guarded_resource:0,flags:0};
    let develop=census.development;
    let tx=!develop && transactional(plan);
    let dataset=!develop && !tx && crate::expr::dataset::guarded_dataset_resources(plan);
    let projected=web_resource_view(&args,develop as u8,tx as u8,dataset as u8,
        plan.facts.flat_view.get() as u8,instances as u8,
        repeat_keys_qualified(plan,instances,census.session_selection) as u8,1,128,256,512).unwrap();
    scope.turns=projected.flags&1!=0;
    scope.guarded_resource=projected.guarded_resource!=0;
    scope.flat=projected.flags&128!=0;
    scope.instances=projected.flags&256!=0;
    scope.qualified_keys=projected.flags&512!=0;
""")
    body=patch(body,'        if (census.shared_region_url || plan.facts.tx_split', '        let baked_row', """
        let empty=selected.is_some_and(|index|region.arms.iter().nth(index)
            .is_none_or(|a|plan.children(None,Some(a))==(&[][..],&[][..])));
        if web_resource_region_skip(census.shared_region_url as u8,plan.facts.tx_split as u8,
            census.region_template as u8,selected.is_some() as u8,empty as u8).unwrap() {
            continue;
        }
""")
    return body.replace('        let indexed = joined && crate::expr::indexed(plan);','')

def order(body,patch):
    body=patch(body,'    let live_styles: Vec<String>', '    if census.control_paint', """
        let ids:Vec<u32>=live_style_pairs.iter().map(|(id,_)|(*id).into()).collect();
        let mut order=vec![0;ids.len()];
        let count=web_resource_style_order(&ids,&mut order).unwrap();
        assert_eq!(count,ids.len() as i64);
        let live_styles:Vec<String>=order.into_iter()
            .map(|idx|std::mem::take(&mut live_style_pairs[idx as usize].1)).collect();
    """).replace('live_style_pairs.sort_by_key(|(style_id, _)| *style_id);','')
    body=patch(body,'        if props::stepped_range(plan, id)', '        let mut choice', """
        let stepped=props::stepped_range(plan,id);
        let range=kind.as_deref()==Some("range");
        if stepped || range {
            let mut minimum=if stepped { format!("min:{}",props::range_min(plan,id,scope)?) } else { String::new() };
            let data=pack(&attrs.iter().map(String::as_str).collect::<Vec<_>>());
            let mut order=vec![0;attrs.len()+1];
            let count=web_resource_attribute_order(stepped as u8,range as u8,&data,&mut order).unwrap();
            attrs=order.into_iter().take(usize::try_from(count).unwrap()).map(|id|{
                if id==0 { std::mem::take(&mut minimum) }
                else { std::mem::take(&mut attrs[(id-1) as usize]) }
            }).collect();
        }
    """)
    body=patch(body,'                let inner = match region.kind {', '                .in_region(id as u32);', """
                let kind=match region.kind {RegionKind::Each=>1,RegionKind::Match=>2,_=>0};
                let bind=web_resource_frame(kind,n.try_into().unwrap(),subject.as_bytes()).unwrap();
                let inner=scope.with((bind&1!=0).then(||v.clone()),
                    if bind&2!=0 { index.clone() } else { None },bind&4!=0)
    """)
    return body
