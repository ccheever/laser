
fn history_policy(plan:&Plan,fragment:bool)->crate::history_input::Input {
    let mut a=crate::history_input::Input::new(&[plan.router.is_some() as u32,fragment as u32,
        PropId::NavigationSplit as u32,PropId::Inert as u32,plan.bindings.len() as u32,
        plan.route_splits.len() as u32,plan.routes.len() as u32,exact_plan::RoutePresentation::Push as u32]);
    for b in plan.bindings.iter(){a.m.extend([(b.kind==exact_plan::BindingKind::Prop) as u32,b.id as u32]);}
    for s in &plan.route_splits{a.m.extend([s.min_pane,s.max_pane]);}
    for r in &plan.routes{a.m.push(r.presentation as u32);}
    for i in 0..plan.nodes.len(){
        a.m.extend([width(plan,i).is_some() as u32,owns_modal_presentation(plan,i) as u32,modal(plan,i) as u32]);
    }
    a
}
fn history_literal(plan:&exact_plan::Plan,code:exact_plan::Code)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[0]);
    for (j,op) in exact_plan::bytecode::instructions(plan.code(code)).take(3).enumerate(){
        let Ok(op)=op else{a.m.push(255);break};
        a.m.push(op.op as u32);
        if j==0 {a.m.push(op.args[0] as u32);}
    }
    a
}
fn history_default(property:PropId,text:Option<&str>)->crate::history_input::Input{
    crate::history_input::Input{m:vec![1,property as u32,PropId::NavigationSplit as u32,PropId::NavigationHistory as u32],
        data:text.unwrap_or_default().as_bytes().to_vec()}
}
fn history_witness(plan:&Plan)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[plan.router.is_some() as u32,has_declaration(plan) as u32,0,plan.nodes.len() as u32]);
    a.m.extend((0..plan.nodes.len()).map(|i|width(plan,i).is_some() as u32));
    a
}
fn history_observe(a:&mut crate::history_input::Input,runner:&DevStyleSnapshot){
    let mut nodes=runner.roots();
    while let Some(id)=nodes.pop(){
        let node=runner.view_node(id).expect("a mounted node");
        nodes.extend(node.child_nodes().map(|child|child.id));
        if let Some(site)=runner.view_site(id){a.m.extend([site.0,stack_root(&node,runner) as u32]);}
    }
}
fn history_attr(plan:&Plan,site:usize,node:&SsrNode<'_>)->crate::history_input::Input{
    crate::history_input::Input{m:vec![2,owns_modal_presentation(plan,site) as u32,node.props.str(PropId::AccessibilityRole).is_some() as u32],
        data:node.props.str(PropId::NavigationPresentation).unwrap_or_default().as_bytes().to_vec()}
}


fn history_stack<'a>(plan:&Plan,runner:&'a DevStyleSnapshot)->(crate::history_input::Input,Vec<Option<&'a Items>>){
    use crate::history_input::Input;
    let mut a=Input::new(&[0,0,0,0]);
    let mut values=vec![];
    if let Some(Value::Record(row))=plan.router.and_then(|id|runner.slot(plan.str(plan.slot(id).name))){
        a.m[1]=1;
        a.m[2]=row.len() as u32;
        if let Some(Value::List(tabs))=row.get(1){
            a.m[3]=1;
            for tab in tabs.iter(){
                if let Value::Record(pair)=tab{
                    let list=match pair.get(1){Some(Value::List(list))=>Some(list),_=>None};
                    a.m.extend([1,pair.len() as u32,list.is_some() as u32,(pair.first()==row.first()) as u32]);
                    values.push(list);
                }else{a.m.extend([0;4]);values.push(None);}
            }
        }
    }
    (a,values)
}
fn history_key(v:&Value)->crate::history_input::Input{
    let mut a=crate::history_input::Input::new(&[1,0,0,0,0]);
    if let Value::Record(fields)=v{
        a.m[1]=1;
        if let Some(Value::Number(n))=fields.first(){
            a.m[2]=1;
            a.m[3]=n.to_bits() as u32;
            a.m[4]=(n.to_bits()>>32) as u32;
        }
    }
    a
}
fn history_columns(plan:&Plan,runner:&DevStyleSnapshot,key:&str)->crate::history_input::Input{
    let mut a=crate::history_input::Input::routes(plan,Some(key));
    a.m.push(plan.route_splits.len() as u32);
    for row in &plan.route_splits {a.m.extend([row.route.0,row.width,row.min_width]);}
    let stack=selected_stack(plan,runner);
    a.m.push(stack.map_or(0,|s|s.len() as u32));
    for v in stack.into_iter().flat_map(|s|s.iter()){
        a.text(&visit_key(v).unwrap_or_default());
        a.text(visit_route_name(v).unwrap_or_default());
    }
    a
}
fn history_modal(plan:&Plan,node:&SsrNode<'_>,runner:&DevStyleSnapshot)->crate::history_input::Input {
    let stack=selected_stack(plan,runner);
    let mut a=crate::history_input::Input::new(&[stack.map_or(0,|s|s.len() as u32)]);
    for v in stack.into_iter().flat_map(|s|s.iter()){a.text(&visit_key(v).unwrap_or_default());}
    if let Some(parent)=node.parent.and_then(|id|runner.view_node(id)){
        for pane in parent.child_nodes(){
            a.text(pane.props.str(PropId::NavigationPresentation).unwrap_or_default());
            a.text(pane.props.str(PropId::NavigationKey).unwrap_or_default());
        }
    }
    a
}
