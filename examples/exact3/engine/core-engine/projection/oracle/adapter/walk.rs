pub(super) fn projection_order(reader:&exact_core::scene_delta::ReaderProjection,roots:&[SlotId],navigation:bool)
 -> Result<Vec<(TextNode,u32,Option<u32>)>,String> {
    let (nodes,edges,roots,mut rows)=projection_inputs(reader,roots,navigation)?;
    let mut order=vec![0;nodes.len()/2];
    match ce_bindings::ce_project(&nodes,&edges,&roots,navigation,&mut order).unwrap() {
        0=>{},
        5=>return Err(fault(exact_core::CoreFault::StaleSlot)),
        7=>return Err(fault(exact_core::CoreFault::StaleBase)),
        _=>return Err("publish every core node in a rooted scene tree".into()),
    }
    Ok(order.chunks_exact(3).map(|r|{
        (rows[r[0] as usize].take().unwrap(),r[1],(r[2]!=0).then_some(r[2]))
    }).collect())
}
