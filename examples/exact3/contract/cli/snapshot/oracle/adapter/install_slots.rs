pub(super) fn placements(plan:&mut Plan) -> Result<(),Vec<CompileError>> {
    let (nodes,offsets,text)=placement_table(plan);
    let mut dst=[0;16];
    let count=cli_k::cli_activity_placements(&nodes,&offsets,&text,&mut dst).unwrap();
    if count == -4 {
        return Err(vec![refusal("snapshot-placement","each activity slot needs one view root",Span::default())]);
    }
    assert_eq!(count,8);
    for (pair,key) in dst.chunks_exact(2).zip(ACTIVITY_PLACEMENTS) {
        let name=exact_plan::StrId(pair[0]);
        if name.0 as usize==plan.strings.len() {plan.strings.push(key);}
        plan.activity_slots.push(ActivitySlotsRow{name,root:NodesId(pair[1])});
    }
    Ok(())
}
