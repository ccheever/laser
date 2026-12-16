// The unmodified membership caller uses active::walk and active::reached.
pub(super) fn observe_case(raw:&mut exact_plan::Plan, offset:usize, seed:u64, out:Option<&mut Vec<serde_json::Value>>) {
    let slot=(seed as usize % raw.slots.len()) as u32;
    let bytes=raw.code.to_mut();
    bytes.truncate(offset);
    bytes.push(6);
    bytes.extend(slot.to_le_bytes());
    bytes.push(40);
    let load=Code {offset:offset as u32,len:6};
    if !raw.arms.is_empty() {
        raw.slots[slot as usize].owner=(seed&1!=0).then_some(ArmsId(0));
    }
    if let Some(r)=raw.regions.first_mut() { r.key=load }
    let plan=Plan::new(raw);
    let mut all=vec![load];
    if seed&2!=0 { all.extend(plan.bindings.iter().map(|b|b.expr)) }
    if seed&4!=0 { all.extend(plan.regions.iter().map(|r|r.subject)) }
    let flags=((seed>>3)&3) as u32;
    let common=(seed>>5) as usize%(all.len()+1);
    let arms=(seed>>9) as usize%3;
    let local=|codes:Vec<Code>|crate::active::walk(&plan,codes).iter()
        .any(|i|i.op==Opcode::LoadSlot && plan.slots[i.args[0] as usize].owner.is_some());
    let wide=flags&1!=0 && local(all.clone());
    let partitioned=flags&1!=0 && flags&2==0 && (arms>1 || wide && arms!=0) && !local(all[..common].to_vec());
    let answer=wide as u32 | ((partitioned as u32)<<1);
    assert_eq!(member_policy(&plan,flags,common,arms,&all),answer,"member {seed}");
    let ids=crate::active::reached(&plan);
    assert_eq!(member_reached(&plan),ids,"reached {seed}");
    if let Some(out)=out {
        let view=shared::code(&plan);
        let owners=plan.slots.iter().map(|s|s.owner.is_some() as u8).collect::<Vec<_>>();
        let MemberRoots{roots,handlers,actions,seeds}=member_roots(&plan);
        let words=|ids:&[u64]|ids.iter().map(u64::to_string).collect::<Vec<_>>();
        let codes=all.iter().copied().map(shared::pack).collect::<Vec<_>>();
        out.push(serde_json::json!([29,[flags,common,arms],&plan.code,
            [words(&codes),words(&view.derives),words(&view.args),words(&view.pages)],answer,
            view.resources,owners]));
        out.push(serde_json::json!([30,view.router,&plan.code,
            [words(&roots),words(&handlers),words(&actions),words(&view.derives),words(&view.args),
             words(&view.pages),words(&view.init)],ids,view.resources,seeds]));
    }
}
