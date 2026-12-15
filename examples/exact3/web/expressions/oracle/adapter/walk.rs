pub(crate) fn walk_inputs(plan:&Plan, mut codes:Vec<Code>, follow:bool)->(u32, Vec<u32>) {
    let roots=codes.len();
    codes.extend(plan.derives.iter().map(|d|d.body));
    let mut groups=vec![u32::try_from(codes.len()).unwrap()];
    for resource in &plan.resources {
        codes.extend(crate::active::resource_inputs(plan,resource));
        groups.push(codes.len().try_into().unwrap());
    }
    let slots=codes.len();
    if follow { codes.extend(plan.slots.iter().map(|s|s.init)); }
    let mut data=vec![];
    let mut rows=vec![];
    for &code in &codes {
        rows.extend([u32::try_from(data.len()).unwrap(),code.len]);
        data.extend_from_slice(plan.code(code));
    }
    let mut marks=vec![0;codes.len()];
    let bits=crate::expr_k::web_dataset_walk(&data,&rows,roots.try_into().unwrap(),
        plan.derives.len().try_into().unwrap(),&groups,follow,&mut marks).unwrap();
    let reached=marks[slots..].iter().enumerate().filter_map(|(id,b)|(*b!=0).then_some(id as u32)).collect();
    (bits.try_into().unwrap(),reached)
}
fn dataset_reads_runtime(plan:&Plan,code:Code)->bool {
    walk_inputs(plan,vec![code],false).0&1!=0
}
