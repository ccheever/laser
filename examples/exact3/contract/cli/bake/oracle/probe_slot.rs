// Run the unmodified slot lookup with synthetic component and non-component frames.
pub fn slot_case(key:u32,seed:u32,n:u32){
    let mut frames=vec![];
    for i in 0..n {
        let x=seed.rotate_left(i*3);
        frames.push(if x&3==0 {
            BakeFrame::When { region:i,slots:HashMap::new() }
        }else{
            BakeFrame::ComponentUse{
                def_id:(x>>2)%4,carrier_region:i,
                slot_arm:(x&16!=0).then_some(ArmsId(x>>5)),
                args:HashMap::new(),values:HashMap::new(),slots:HashMap::new()
            }
        });
    }
    struct Slot {def: NodesId}
    let sl=Slot {def: NodesId(key)};
    SLOT_LOOKUP
    let mut answer=vec![];
    if let Some((pos,arm))=found {
        answer.extend((pos as u32).to_le_bytes());
        answer.extend(arm.map_or(u32::MAX,|a|a.0).to_le_bytes());
    }
    crate::vector("slot",&crate::slot_loan::pack(&frames,key),&answer);
}
