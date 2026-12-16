    let mut spans=Vec::new();
    plan.each_code(&mut |code|spans.push(crate::vp::plan_view::pack(code)));
    let bodies=plan.derives.iter().map(|row|crate::vp::plan_view::pack(row.body)).collect::<Vec<_>>();
    let mut uses=vec![0;baked.len()];
    let available=baked.iter().map(|v|v.is_some() as u8).collect::<Vec<_>>();
    let mut bake=vec![0u8;baked.len()];
    assert_eq!(k::web_viewport_bake_plan(&plan.code,&spans,&bodies,&available,&mut uses,&mut bake).unwrap(),0);
    for (id,value) in baked.into_iter().enumerate().rev(){
        if bake[id]!=0 {plan.derives[id].body=literal(plan,&value.unwrap());}
    }
}
