fn ce_slot_bits(id:SlotId)->u64 {
    (u64::from(id.generation)<<32)|u64::from(id.slot)
}

pub(super) fn projection_inputs(reader:&exact_core::scene_delta::ReaderProjection,roots:&[SlotId],navigation:bool)
 -> Result<(Vec<u64>,Vec<u64>,Vec<u64>,Vec<Option<TextNode>>),String> {
    let mut rows=Vec::new();
    let mut nodes=Vec::new();
    let mut edges=Vec::new();
    for i in 0..reader.len() {
        let row=reader.node_at(i).ok_or_else(||fault(exact_core::CoreFault::StaleSlot))?;
        let parent=row.layout.and_then(|l|l.parent).map_or(u64::MAX,ce_slot_bits);
        let children=reader.child_order(row.id);
        let back=navigation && row.properties.string(StringProperty::NavigationBack).is_some();
        nodes.extend([ce_slot_bits(row.id),row.number.into(),parent,edges.len() as u64,children.len() as u64,back as u64]);
        rows.push(Some(row));
        for j in 0..children.len(){
            edges.push(ce_slot_bits(children.get(j).ok_or_else(||fault(exact_core::CoreFault::StaleBase))?));
        }
    }
    Ok((nodes,edges,roots.iter().copied().map(ce_slot_bits).collect(),rows))
}
