    let mut refs=Vec::new();
    let mut offsets=vec![0];
    for row in &plan.derives {
        refs.extend(references(plan,row.body).map(|x|x as u32));
        offsets.push(refs.len() as u32);
    }
    let available=baked.iter().map(|v|v.is_some() as u8).collect::<Vec<_>>();
    let mut bake=vec![0u8;baked.len()];
    assert_eq!(k::web_viewport_bake(&available,&offsets,&refs,&mut uses,&mut bake).unwrap(),0);
    for (id,value) in baked.into_iter().enumerate().rev(){
        if bake[id]!=0 {plan.derives[id].body=literal(plan,&value.unwrap());}
    }
}
