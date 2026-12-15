def install(body,patch):
    body=patch(body,'                    if (prop == PropId::Destructive','                        let raw = read(census);','''
                    let head = (node.node_type == NodeType::Head as u8)
                        .then(|| crate::head::field(prop)).flatten();
                    let controlled = || crate::projection::nodes::needs_control(plan, node_site, &node);
                    let action=web_resource_property(b.id.into(),tag.as_bytes(),
                        census.unreachable_destructive.contains(&NodesId(node_site as u32)) as u8,split as u8,
                        (split && crate::routes::split::owns_property(plan,node_site,prop)) as u8,
                        crate::routes::split::default_binding(plan,prop,b.expr) as u8,
                        (prop==PropId::NavigationPresentation && crate::routes::split::owns_modal_presentation(plan,node_site)) as u8,
                        head.is_some() as u8, (!outlet.is_empty()) as u8,
                        (prop==PropId::NavigationKey && crate::routes::split::pane(plan,node_site)) as u8,
                        crate::routes::joined(plan) as u8, (census.development && plan.router.is_some()) as u8,
                        plan.handlers.iter().any(|h|h.event==exact_plan::EventKind::Navigate) as u8,
                        (prop==PropId::Value && controlled()) as u8,
                        (matches!(prop,PropId::NativeViewModuleName|PropId::NativeViewProps) && plan.facts.modules.admits_view(plan,&node)) as u8,
                        (node.node_type==NodeType::List as u8) as u8,
                        heading.is_some() as u8,props::dataset(&b) as u8).unwrap();
                    if action==1 { return Ok(()); }
                    if action==2 {
''')
    body=patch(body,'                    let head = (node.node_type == NodeType::Head as u8)\n                        .then(|| crate::head::field(prop))\n','                    let inert_prop =','')
    body=body.replace('if props::dataset(&b) {','if action==6 {').replace('} else if inert_key {','} else if action==4 {').replace('} else if prop == PropId::Text {','} else if action==5 {')
    body=patch(body,'                    } else if !(prop == PropId::AccessibilityRole','                        let expr = props::expression_scoped(','''
                    } else if !web_resource_omit(b.id.into(),value.as_bytes(),pressable as u8,editable_button as u8,
                        b.written as u8,(node.node_type==NodeType::Control as u8) as u8,props::omitted(prop,&value) as u8,
                        (prop==PropId::Checked && controlled()) as u8).unwrap() {
''')
    body=patch(body,'                if !plan.baked_arm(a)','                let inner = match region.kind', '''
                let action=web_resource_arm_action(plan.baked_arm(a) as u8,
                    crate::bindings::dead_length_arms(plan).contains(&a) as u8,
                    selected.is_none_or(|selected|selected==n) as u8,census.literal_regions as u8,
                    (plan.children(None,Some(a))==(&[][..],&[][..])) as u8).unwrap();
                if action==0 { return Ok((None,scope.clone())); }
                if action==1 { return Ok((Some("[]".to_owned()),scope.clone())); }
''')
    body=patch(body,'        if region.kind == RegionKind::Each\n            && lazy_window.is_none()', '            plan.facts.view_each.set(true);', '''
        let used=|retained|web_resource_each_used((region.kind==RegionKind::Each) as u8,lazy_window.is_some() as u8,retained).unwrap();
        if used(0) && used(crate::viewport_list::retained(plan,id) as u8) {
''')
    body=body.replace('format!("routeLocal({i},k,()=>{value})")','''draft(value.len()+40,|dst|web_resource_route_local(i.try_into().unwrap(),1,value.as_bytes(),dst).unwrap())?''')
    body=body.replace('format!("routeLocal({i},k)")','''draft(40,|dst|web_resource_route_local(i.try_into().unwrap(),0,b"",dst).unwrap())?''')
    for n,msg in enumerate(['resource routes or mutations','resource needs a declared source','resource source argument count','resource request needs constant string arguments']):
        body=body.replace('"'+msg+'".into()',f'resource_failure({n})')
    return body.replace('"resource region beyond keyed each and option match".to_string()','resource_failure(7)').replace('.ok_or("event arguments exceed action parameters")?', '.ok_or_else(||resource_failure(8))?').replace('"resource binding projection".into()','resource_failure(9)')
