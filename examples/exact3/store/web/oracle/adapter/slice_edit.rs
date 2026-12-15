let mut remove=Vec::new();
let oldest=k==oldest;
for part in &list[..taken] {
    let (tail,within)=rest.map_or((0,0),|p|(u64::from(p.file)+1,p.offset));
    let op=crate::k::sw_slice_remove(&output.state,output.pins.as_flattened(),part.file,part.offset,Some(part)==whole,oldest,tail,within).unwrap();
    match op {
        0=>(),
        1=>remove.push(part.first.clone()),
        2=>{remove.push(part.first.clone());gone.push((part.file,part.offset));}
        _=>unreachable!()
    }
}
let mut insert=Vec::new();
let mut parts=full[k][..starts[k]].to_vec();
if oldest {
    let taken_places=SlicePlaces::new(&list[..taken]);
    for part in &written.output {
        let op=crate::k::sw_slice_output(&taken_places.state,taken_places.pins.as_flattened(),part.file,part.offset,oldest).unwrap();
        if op==2 {insert.push(part.clone());}
        if op!=0 {parts.push(part.clone());}
    }
}
