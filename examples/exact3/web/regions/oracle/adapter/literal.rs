    let opcodes=|body|super::wire(&code(plan,body));
    let types=plan.slots.iter().map(|s|plan.type_(s.ty).kind as u8).collect::<Vec<_>>();
    let route=|r:&exact_plan::RoutesRow| {
        r.render==RenderPolicy::Build && r.activate==ActivatePolicy::Inferred && r.paint==PaintPolicy::Settled
        && !r.tab && plan.str(r.pages).is_empty() && r.pages_args.len==0
        && regions_k::web_regions_literal_route(plan.str(r.name).as_bytes(),plan.str(r.pattern).as_bytes(),r.notfound).unwrap()
    };
    let alias=|d:&exact_plan::DerivesRow|{
        regions_k::web_regions_alias(router.0,d.owner.is_some(),d.unsettled,&opcodes(d.body)).unwrap()
    };
    let view=super::plan_view::view(plan);
    let params=plan.params.iter().map(|p|plan.type_(p.ty).kind as u8).collect::<Vec<_>>();
    let action=|id:usize,handler:u32| {
        let a=&plan.actions[id];
        let writes=a.writes.iter().map(|id|plan.write(id).slot.0).collect::<Vec<_>>();
        regions_k::web_regions_action_view(router.0,id.try_into().unwrap(),handler,&view.actions,
            &view.handlers,&params,&writes,&opcodes(a.body),&types).unwrap()
    };
    let scope=expr::Scope::default();
    let binding=|b:exact_plan::BindingsRow| {
        let is_literal=literal(b.expr);
        let text=if is_literal && b.kind==BindingKind::Prop && b.id==PropId::Text as u16 {
            expr::constant(plan,b.expr,&scope).is_some_and(|v|v.as_str().is_none_or(|s|!s.contains('\r')))
        } else {false};
        let ops=code(plan,b.expr);
        let tint= b.kind==BindingKind::Style && b.id==StyleId::TextColor as u16 && ops.len()==8 &&
            ["inherit","LinkText"].iter().all(|value|[4,6].iter().any(|&i|ops[i].op==Op::Str && plan.str(exact_plan::StrId(ops[i].args[0]as u32))==*value));
        regions_k::web_regions_literal_binding(router.0,b.kind as u32,b.id as u32,&super::wire(&ops),is_literal,text,tint).unwrap()
    };
    let table=super::RegionPatterns::literal(plan);
    let links=|(site,node):(usize,exact_plan::NodesRow)| {
        let flags=regions_k::web_regions_link_view(&view.nodes,&view.bindings,
            site.try_into().unwrap(),PropId::Href as u32,PropId::Markup as u32).unwrap();
        assert_ne!(flags,0);
        let link=flags&2!=0;
        let markdown=flags&4!=0;
