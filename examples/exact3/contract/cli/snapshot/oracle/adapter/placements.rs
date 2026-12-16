fn placement_table(plan:&Plan) -> (Vec<u32>,Vec<u32>,Vec<u8>) {
    let mut nodes=Vec::new();
    for row in plan.nodes.iter() {
        nodes.extend([row.parent.map_or(u32::MAX,|p|p.0),row.arm.map_or(u32::MAX,|a|a.0)]);
    }
    let mut offsets=vec![0];
    let mut text=Vec::new();
    for s in plan.strings.iter() {
        text.extend(s.as_bytes());
        offsets.push(u32::try_from(text.len()).unwrap());
    }
    (nodes,offsets,text)
}
