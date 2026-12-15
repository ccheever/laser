fn ordered_parts(parts:&mut Vec<(usize,usize)>,low:bool)->Vec<u32>{
    let mut ids=parts.iter().map(|&(a,b)|u32::try_from(if low{a}else{b}).unwrap()).collect::<Vec<_>>();
    let n=group_bridge::p3_window_unique(&mut ids).unwrap();
    ids.truncate(n as usize);
    parts.clear();
    parts.extend(ids.iter().map(|&id|if low{(id as usize,0)}else{(0,id as usize)}));
    ids
}
fn in_window(placed:&Geometry,id:usize,bound:Aabb,slop:f32)->bool{
    let area=group_bridge::P3Box{lo:body::kv(bound.min),hi:body::kv(bound.max)};
    group_bridge::p3_window_accept(&geometry::k_frame(placed),geometry::k_store(placed),id as u64,&area,slop).unwrap()
}
