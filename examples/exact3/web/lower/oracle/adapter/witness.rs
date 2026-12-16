fn witness_inputs(plan:&exact_plan::Plan)->(Vec<u8>,Vec<u32>,Vec<u32>,Vec<u8>){
    let mut text=plan.code.to_vec();
    let mut strings=Vec::new();
    for s in plan.strings.iter() {
        strings.extend([u32::try_from(text.len()).unwrap(),s.len().try_into().unwrap()]);
        text.extend_from_slice(s.as_bytes());
    }
    let mut rows=Vec::new();
    for (name,code,args) in plan.derives.iter().map(|d|(d.name,d.body,0))
        .chain(plan.actions.iter().map(|a|(a.name,a.body,a.params.len))) {
        let i=name.0 as usize*2;
        rows.extend([strings[i],strings[i+1],code.offset,code.len,args]);
    }
    let slots:Vec<_>=plan.slots.iter().flat_map(|s|[plan.type_(s.ty).kind as u8,s.persist as u8]).collect();
    (text,strings,rows,slots)
}
fn build_witness_with_digest(plan:&exact_plan::Plan,artifact_sha256:String,recipe_digest:&str)->LoweringWitness {
    let (text,strings,rows,slots)=witness_inputs(plan);
    let (data,idx)=publish(&artifact_sha256,recipe_digest,&text,&strings,&rows,
        plan.derives.len().try_into().unwrap(),&slots,plan.router.is_some());
    let get=|i:usize| {
        let off=idx[i] as usize;
        std::str::from_utf8(&data[off..off+idx[i+1] as usize]).unwrap().to_owned()
    };
    let n=idx[4] as usize;
    LoweringWitness {
        artifact_sha256:get(0), build_recipe_sha256:get(2),
        bodies:(0..n).map(|j| BodyWitness{body:get(6+6*j),plan_code_sha256:get(8+6*j),emitted_js:get(10+6*j)}).collect(),
        unvalidated:(0..idx[5] as usize).map(|j|get(6+6*n+2*j)).collect()
    }
}
