    let interval = regions.and_then(|r| (r.interval)(p));
    let mut span = interval.map_or([0;3], |s| [1+u64::from(s.parent.0), s.first.into(), s.first.into()]);
    let mut nodes = Vec::new();
    for n in p.nodes.iter() {
        // Interval.last is private. Project its last observed child through
        // the public membership query. Only actual children can be skipped.
        if interval.is_some_and(|s| s.contains(n.parent,n.order)) {
            span[2] = span[2].max(n.order.into());
        }
        nodes.extend([n.parent.map_or(0,|id|1+u64::from(id.0)), n.order.into(), n.arm.is_some() as u64]);
    }
    let mut filtered = vec![0;nodes.len()];
    let mut order = vec![0;nodes.len()/3];
    let mut work = vec![0;(order.len()+1)*5];
    let mut result = [0;3];
    let status = crate::styles::ffi::cp_mount_order(&nodes,&span,&mut filtered,&mut work,&mut order,&mut result).unwrap();
    assert_eq!(status,0);
    order.truncate(result[0] as usize);
    (order.into_iter().map(|n| NodesId(n as u32)).collect(),
     (result[1] != 0).then(||(interval.unwrap().parent,result[2] as usize)))
