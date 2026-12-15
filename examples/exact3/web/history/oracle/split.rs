fn history_site_flags(plan:&Plan,i:usize)->[u32;3]{
    [width(plan,i).is_some() as u32,owns_modal_presentation(plan,i) as u32,modal(plan,i) as u32]
}

#[cfg(test)]
pub(super) fn history_split_probes(plan:&Plan)->Vec<u8>{
    use crate::history_input::Input;
    let mut flags=vec![has_declaration(plan) as u8,has_resizable(plan) as u8,selected(plan) as u8,
        active(plan,&Census::default()) as u8,has_route_modal(plan) as u8,0,0];
    // MODAL
    flags[5]=has_modal as u8; flags[6]=authored_inert as u8;
    history_policy(plan,false).record("split_policy",&flags);
    for b in plan.bindings.iter().take(12){
        let mut bytes=vec![0];
        if literal_value(plan,b.expr).is_some(){
            bytes[0]=1;
            bytes.extend((exact_plan::bytecode::instructions(plan.code(b.expr)).next().unwrap().unwrap().args[0] as u32).to_le_bytes());
        }
        history_literal(plan,b.expr).record("split_property",&bytes);
    }
    for prop in [PropId::NavigationSplit,PropId::NavigationHistory,PropId::NavigationKey]{
        for text in [None,Some("none"),Some("back forward"),Some("back ")]{
            history_default(prop,text).record("split_property",&[browser_default(prop,||text) as u8]);
        }
    }
    Input::new(&[4]).record("split_property",MODAL_ESCAPE_JS.as_bytes());
    let mut a=history_witness(plan);
    let encode=|v:Option<usize>|->Vec<u8>{
        let mut bytes=vec![0];if let Some(i)=v{bytes[0]=2;bytes.extend((i as u32).to_le_bytes());}bytes
    };
    a.record("split_witness",&encode(unwitnessed(plan,&[]).unwrap()));
    for i in 0..plan.nodes.len(){
        for on in [true,false]{
            let mut attrs=vec![];
            push_placeholder_attr(on,plan,i,PropId::NavigationSplit,&mut attrs);
            Input::new(&[3,on as u32,1,is_placeholder(plan,i) as u32]).record("split_property",attrs.join("").as_bytes());
        }
    }
    if plan.router.is_none(){return flags}
    for url in ["/","/first","/second"] {
        let Ok(runner)=crate::projection::boot(exact_plan::Plan::clone(plan),url) else{continue};
        let mut a=history_witness(plan);
        history_observe(&mut a,&runner);
        let docs=vec![(url.to_string(),String::new())];
        a.record("split_witness",&encode(unwitnessed(plan,&docs).unwrap()));
        let (input,lists)=history_stack(plan,&runner);
        let mut reply=vec![0];
        if let Some(stack)=selected_stack(plan,&runner){
            let index=lists.iter().position(|s|s.is_some_and(|v|std::ptr::eq(v,stack))).unwrap();
            reply[0]=1;reply.extend((index as u32).to_le_bytes());
            for v in stack.iter(){
                let key=visit_key(v);
                let mut bytes=vec![key.is_some() as u8];
                bytes.extend(key.unwrap_or_default().bytes());
                history_key(v).record("split_stack",&bytes);
            }
        }
        input.record("split_stack",&reply);
        for key in ["0","1","2","3","missing"]{
            let mut result=vec![0];
            if let Some((width,col))=cold_decl_split_info(plan,&runner,key){
                result[0]=1;result.push(col as u8);
                if let Some((w,min))=width{result.extend(w.to_le_bytes());result.extend(min.to_le_bytes());}
            }
            history_columns(plan,&runner,key).record("split_columns",&result);
        }
        let mut nodes=runner.roots();
        while let Some(id)=nodes.pop(){
            let node=runner.view_node(id).unwrap();
            nodes.extend(node.child_nodes().map(|child|child.id));
            history_modal(plan,&node,&runner).record("split_modal",&[cold_modal(plan,&node,&runner) as u8]);
            let text=node.props.str(PropId::NavigationKey).unwrap_or_default();
            let mut answer=vec![0];
            if let Ok(id)=text.parse::<u64>(){
                answer[0]=1;answer.extend(id.to_le_bytes());
                Input::new(&[3,runner.visit_location(id).is_some() as u32,runner.location_beneath(id).is_some() as u32]).record("split_stack",&[stack_root(&node,&runner) as u8]);
            }
            Input{m:vec![2],data:text.as_bytes().to_vec()}.record("split_stack",&answer);
            if let Some(site)=runner.view_site(id){
                let mut text=String::new();
                append_cold_modal_attrs(plan,site.0 as usize,&node,&mut text);
                history_attr(plan,site.0 as usize,&node).record("split_property",text.as_bytes());
            }
        }
    }
    flags
}
