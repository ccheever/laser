let len=pointers.len();
let mut input=vec![[0u64;4];len];
for (p,&b) in input.iter_mut().zip(pointers){
    if k::sw_detached_decode(b,p).unwrap(){
        p[3]=files.get(&(p[0] as u32)).filter(|f|f.values).map_or(0,|f|f.end);
    }
}
let mut order=vec![0u32;len];
let mut ext=vec![[0u64;4];len];
let mut places=vec![[0u64;2];len];
let n=k::sw_detached_plan(input.as_flattened(),&mut order,ext.as_flattened_mut(),places.as_flattened_mut(),joins.joined,joins.gap,joins.total).unwrap() as usize;
let left:Vec<u32>=ext[..n].iter().map(|e| e[3] as u32).collect();
Self{
    extents:ext[..n].iter().map(|e|(e[0] as u32,e[1],e[2])).collect(),
    places:places.into_iter().map(|[e,offset]|e.checked_sub(1).map(|id|(id as usize,offset))).collect(),
    order,
    count:left.clone(),
    left,
    read:vec![Extent::Unread;n],
    spent:None
}
