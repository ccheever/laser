fn pan_conflict(plan:&exact_plan::Plan, v:&at_views::Views, fields:&[u32], i:usize,
                canvas:bool, code:&mut [u32], stack:&mut [u8])->u32 {
    let mask=crate::at_bridge::at_selection_pan_conflict(&v.nodes,&v.bindings,&v.events,
        &plan.code,&v.spans,&v.text,fields,i.try_into().unwrap(),canvas,code,stack).unwrap();
    assert!(mask<8);
    mask
}
