    use exact_scene::Reorder;
    let ids: alloc::collections::BTreeMap<_,_>=(0..reader.len())
        .filter_map(|i|reader.node_at(i)).enumerate().map(|(i,r)|(r.id,i as u64+1)).collect();
    let mut names=vec![String::new()];
    let mut intern=alloc::collections::BTreeMap::new();
    let mut text=|s:String| *intern.entry(s.clone()).or_insert_with(||{
        names.push(s);
        names.len() as u64-1
    });
    let mut rows=Vec::new();
    for row in (0..reader.len()).filter_map(|i|reader.node_at(i)) {
        let held=numbers.held(row.id);
        let list=site_of(row.id).is_some_and(|(_,s)|s.node_type==NodeType::List as u8);
        let props=&row.properties;
        let flags=u64::from(list) | (u64::from(held.is_some())<<1)
            | (u64::from(carried_bool(props,PropId::Disabled)==Some(true))<<2)
            | (u64::from(carried_bool(props,PropId::Inert)==Some(true))<<3);
        let parent=row.layout.and_then(|l|l.parent).and_then(|id|ids.get(&id)).copied().unwrap_or(0);
        let id=props.owned(StringProperty::Id).ok().flatten().filter(|s|!s.is_empty());
        let len=id.as_ref().map_or(0,|s|s.len() as u64);
        let key=carried_str(props,PropId::ListItemKey).and_then(|s|s.strip_prefix("s:").map(ToOwned::to_owned));
        let group=carried_str(props,PropId::ReorderGroup).filter(|s|!s.is_empty());
        let handle=carried_str(props,PropId::ReorderFor).filter(|s|!s.is_empty());
        let position=carried_num(props,PropId::AccessibilityPosInSet).unwrap_or_default();
        let port=core.scroll_port(row.id);
        rows.extend([parent,flags,u64::from(held.unwrap_or(0)),id.map_or(0,&mut text),
            group.map_or(0,&mut text),handle.map_or(0,&mut text),key.map_or(0,&mut text),
            position.to_bits(),u64::from(core.list_total_count(row.id).unwrap_or_default()),
            port.as_ref().map_or(0,|p|u64::from(p.top.to_bits())),
            port.as_ref().map_or(0,|p|u64::from(p.padding[0].to_bits())),len]);
    }
    let mut work=vec![0;4*ids.len()];
    let mut dst=vec![0;30*ids.len()];
    let count=input_k::ce_input_publish_reorder(&rows,&mut work,&mut dst).unwrap();
    assert_ne!(count,u32::MAX);
    for r in dst.chunks_exact(10).take(count as usize) {
        let value=names[r[8] as usize].clone()+&names[r[9] as usize];
        crate::publication::insert(sides,Reorder::new(r[0],r[1],r[2],r[3],r[4],r[5],r[6],f32::from_bits(r[7])),value);
    }
