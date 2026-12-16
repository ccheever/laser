    use crate::vp::plan_view as shared;
    let v=shared::view(plan);
    let c=shared::code(plan);
    let mut arms = Vec::new();
    for arm in r.arms.iter() {
        let (child, pane) = crate::bindings::codes(plan, None, Some(arm));
        arms.push((u64::from(pane) << 32) | child.len() as u64);
        arms.extend(child.into_iter().map(shared::pack));
    }
    let mut raw = vec![0; arms.len()+2];
    let size = k::web_viewport_roots(&v.regions,id as u32,&arms,&mut raw).unwrap();
    assert!(size >= 0);
    let navigation = size >> 32 != 0;
    raw.truncate(size as u32 as usize);
    let codes = raw.iter().map(|&pair| exact_plan::Code {
        offset: (pair >> 32) as u32, len:pair as u32
    }).collect::<Vec<_>>();
    let live=plan.facts.replies.reads_live_markdown(&codes);
    let validated=(0..c.derives.len()).map(|i|crate::derive::validates(plan,i as u32) as u8).collect::<Vec<_>>();
    let paged=(0..plan.resources.len()).map(|i|plan.pagination(exact_plan::ResourcesId(i as u32)).is_some() as u8).collect::<Vec<_>>();
    let leaves=crate::leaf_updates::enabled(plan).then(||crate::leaf_updates::slots(plan));
    let state=plan.slots.iter().enumerate().map(|(i,s)|flags(&[s.owner.is_some(),
        leaves.is_some_and(|set|set.contains(&(i as u32)))]) as u8).collect::<Vec<_>>();
    let mut bodies=vec![0;c.derives.len()];
    let mut ends=vec![0;plan.resources.len()];
    let mut inputs=vec![0;c.args.len()+c.pages.len()+8];
    let mut stack=vec![0;raw.len()+32];
    let mut ins=vec![0;384];
    loop {
        let n=k::web_viewport_list_walk(&plan.code,&raw,&c.derives,&c.args,&c.pages,&c.resources,
            &validated,&mut bodies,&mut inputs,&mut ends,&mut stack,&mut ins).unwrap();
        if n==-1 {
            assert!([inputs.len(),stack.len(),ins.len()].into_iter().any(|n|crate::vp::grow(n).is_some()));
            inputs.resize(crate::vp::grow(inputs.len()).unwrap_or(inputs.len()),0);
            stack.resize(crate::vp::grow(stack.len()).unwrap_or(stack.len()),0);
            ins.resize(crate::vp::grow(ins.len()).unwrap_or(ins.len()),0);
            continue
        }
        ins.truncate(usize::try_from(n).unwrap());
        break
    }
    let mut requests=vec![0;ins.len()/6+2];
    let n=k::web_viewport_versions(&ins,c.router,navigation,scope.flat,live,crate::resource::slots(plan),
        &state,&validated,&paged,&mut vec![0;validated.len()],&mut requests).unwrap();
    assert!(n>=0);
    let deps=(|| -> Checked<Vec<String>> {
        let mut values=Vec::new();
        for &request in &requests[..n as u32 as usize] {
            let op=(request>>32) as u32;
            let id=request as u32;
            match op {
                1=>values.extend(scope.values(plan)),
                7=>values.push(crate::derive::call(plan,id,scope)?),
                _=>{
                    let mut bytes=[0;64];
                    let len=k::web_viewport_version_text(op,id,&mut bytes).unwrap();
                    let value=String::from_utf8(bytes[..usize::try_from(len).unwrap()].to_vec()).unwrap();
                    if op==3 {return Err(value)}
                    values.push(value);
                }
            }
        }
        let mut bytes=String::new();
        let ends=values.iter().map(|s|{bytes.push_str(s);bytes.len() as u32}).collect::<Vec<_>>();
        let mut order=vec![0;ends.len()+1];
        let len=k::web_viewport_order_versions(bytes.as_bytes(),&ends,n>>32!=0,&mut order).unwrap();
        Ok(order[..usize::try_from(len).unwrap()].iter().map(|&v|
            if v==0 {"nav".to_owned()}else{values[v as usize-1].clone()}).collect())
    })();
    // CHECK_INPUTS
    let deps=deps?;
