    use exact_scene::Reorder;
    let mut ids=Vec::new();
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let key=|id:exact_core::SlotId|(u64::from(id.generation)<<32)|u64::from(id.slot);
    let mut rows=Vec::new();
    for row in (0..reader.len()).filter_map(|i|reader.node_at(i)) {
        let held=numbers.held(row.id);
        let list=site_of(row.id).is_some_and(|(_,s)|s.node_type==NodeType::List as u8);
        let props=&row.properties;
        let flags=u64::from(list) | (u64::from(held.is_some())<<1)
            | (u64::from(carried_bool(props,PropId::Disabled)==Some(true))<<2)
            | (u64::from(carried_bool(props,PropId::Inert)==Some(true))<<3);
        ids.push(key(row.id));
        let parent=row.layout.and_then(|l|l.parent).map_or(u64::MAX,key);
        for value in [props.owned(StringProperty::Id).ok().flatten(),carried_str(props,PropId::ReorderGroup),
                      carried_str(props,PropId::ReorderFor),carried_str(props,PropId::ListItemKey)]{
            names.extend_from_slice(value.as_deref().unwrap_or_default().as_bytes());
            ends.push(u32::try_from(names.len()).unwrap());
        }
        let position=carried_num(props,PropId::AccessibilityPosInSet).unwrap_or_default();
        let port=core.scroll_port(row.id);
        rows.extend([parent,flags,u64::from(held.unwrap_or(0)),0,0,0,0,
            position.to_bits(),u64::from(core.list_total_count(row.id).unwrap_or_default()),
            port.as_ref().map_or(0,|p|u64::from(p.top.to_bits())),
            port.as_ref().map_or(0,|p|u64::from(p.padding[0].to_bits())),0]);
    }
    let mut work=vec![0;4*ids.len()];
    let mut dst=vec![0;30*ids.len()];
    let count=input_k::ce_input_project_reorder(&ids,&names,&ends,&mut rows,&mut work,&mut dst).unwrap();
    assert_ne!(count,u32::MAX);
    let mut bytes=vec![0;names.len()];
    for r in dst.chunks_exact(10).take(count as usize) {
        let n=input_k::ce_input_render_reorder(&names,&ends,r[1],r[8],r[9],&mut bytes).unwrap();
        let value=core::str::from_utf8(&bytes[..n as usize]).unwrap().to_owned();
        crate::publication::insert(sides,Reorder::new(r[0],r[1],r[2],r[3],r[4],r[5],r[6],f32::from_bits(r[7])),value);
    }
