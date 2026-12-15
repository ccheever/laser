fn plan_uses_segments(plan:&Plan,group:&str,item:&str,state:PropId)->bool{
    use exact_plan::BindingKind;
    if !plan_uses_prop(plan,state){return false}
    let mut matched=false;
    for node in plan.nodes.iter(){
        let mut bits=0;
        let update=|b,tag,value:Option<&str>|crate::adapter::k::mac_segment_role(b,tag,value.is_some(),
            value.unwrap_or_default().as_bytes(),group.as_bytes(),item.as_bytes()).unwrap();
        for binding in node.bindings.iter().map(|id|plan.binding(id)){
            let tag=match binding.kind {
                BindingKind::Prop if binding.id==PropId::AccessibilityRole as u16=>1,
                BindingKind::Style if binding.id==exact_schema::StyleId::Appearance as u16=>2,
                _=>continue,
            };
            bits=update(bits,tag,crate::adapter::literal_string(plan,binding.expr));
        }
        match update(bits,0,None){2=>return false,1=>matched=true,_=>{}}
    }
    matched
}
fn plan_uses_window_links(plan:&Plan)->bool{
    plan.nodes.iter().any(|node|{
        let mut bits=0;
        for b in node.bindings.iter().map(|id|plan.binding(id)){
            if b.kind!=exact_plan::BindingKind::Prop{continue}
            let tag=match PropId::from_wire(b.id){
                Some(PropId::Href)=>1,Some(PropId::Target)=>2,
                Some(PropId::AccessibilityKeyShortcuts)=>3,_=>continue
            };
            let v=crate::adapter::literal_string(plan,b.expr);
            bits=crate::adapter::k::mac_window_link(bits,tag,v.is_some(),v.unwrap_or_default().as_bytes()).unwrap();
        }
        crate::adapter::k::mac_window_link(bits,0,false,&[]).unwrap()!=0
    })
}
fn plan_uses_menu_placement(plan:&Plan,token:&str)->bool{
    plan.bindings.iter().any(|b|{
        if b.kind!=exact_plan::BindingKind::Prop||b.id!=PropId::MenuPlacement as u16{return false}
        let v=crate::adapter::literal_string(plan,b.expr);
        crate::adapter::k::mac_menu_placement(v.unwrap_or_default().as_bytes(),token.as_bytes(),v.is_some()).unwrap()
    })
}
fn uses_shared_editor(plan:&Plan)->bool{
    plan.nodes.iter().any(|node|node.node_type==NodeType::TextInput as u8 &&
        !node.bindings.iter().map(|id|plan.binding(id)).any(|b|{
            if b.kind!=exact_plan::BindingKind::Prop{return false}
            let tag=match PropId::from_wire(b.id){
                Some(PropId::SemanticTag)=>1,Some(PropId::Type)=>2,Some(PropId::Multiple)=>3,_=>return false
            };
            let value=if tag==3{""}else{crate::adapter::literal_string(plan,b.expr).unwrap_or_default()};
            crate::adapter::k::mac_editor_excluded(tag,value.as_bytes()).unwrap()
        }))
}
fn plan_uses_prop(plan:&Plan,prop:PropId)->bool{
    let ids=plan.bindings.iter().map(|b|if b.kind==exact_plan::BindingKind::Prop{u32::from(b.id)}else{u32::MAX}).collect::<Vec<_>>();
    crate::adapter::k::mac_has_prop(&ids,prop as u32).unwrap()
}
