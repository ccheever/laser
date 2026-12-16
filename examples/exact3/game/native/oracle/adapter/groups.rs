// Flatten string loans once. K owns the permutation, ordinal and run count.
fn grouped<'a>(pairs:impl Iterator<Item=(&'a str,&'a str)>)->(Vec<u32>,Vec<u32>,Vec<u32>){
    let mut bytes=Vec::new();
    let mut rows=Vec::new();
    for (a,b) in pairs {
        let start=bytes.len();
        bytes.extend_from_slice(a.as_bytes());
        let mid=bytes.len();
        bytes.extend_from_slice(b.as_bytes());
        rows.push(gn::GnGroup{start:start.try_into().unwrap(),mid:mid.try_into().unwrap(),
                             end:bytes.len().try_into().unwrap()});
    }
    let mut ids=vec![0;rows.len()];
    let mut ranks=vec![0;rows.len()];
    let mut counts=vec![0;rows.len()];
    let n=gn::gn_groups(&bytes,&rows,&mut ids,&mut ranks,&mut counts).unwrap();
    ids.truncate(n.try_into().unwrap());
    counts.truncate(ids.len());
    (ids,ranks,counts)
}

fn palette(bytes:&[u8])->impl Iterator<Item=([u8;4],u64)> {
    let mut keys=vec![0;bytes.len()/4];
    let mut counts=vec![0;keys.len()];
    let n=gn::gn_palette(bytes,&mut keys,&mut counts).unwrap();
    keys.into_iter().zip(counts).take(n.try_into().unwrap()).map(|(key,n)|(key.to_be_bytes(),n.into()))
}
