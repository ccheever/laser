pub(super) fn positions(w:&[u64], commands:&[Command], text:&mut Vec<u8>) -> Vec<u32> {
    let ids:Vec<_>=(0..w[0] as usize).map(|i|w[5+28*i]).collect();
    let mut members=vec![];
    let mut ranges=vec![];
    for command in commands {
        let start=u32::try_from(members.len()).unwrap();
        for id in &command.units { members.push(put(text,id)); }
        ranges.push((start as u64)<<32 | command.units.len() as u64);
    }
    let mut dst=vec![0;ids.len()];
    assert!(lo_dispatch_positions(text,&ids,&members,&ranges,&mut dst).unwrap());
    hit("positions");
    dst
}

pub(super) fn dependencies(units:&Units,commands:&[Command])->Vec<Vec<usize>> {
    let mut text=vec![];
    let mut names=vec![];
    let mut rows=vec![];
    for command in commands {
        let u=command.units.first().map(|id|units.units.iter().rfind(|u|&u.id==id).unwrap());
        rows.push(u.and_then(|u|u.publishes.as_deref()).map_or(u64::MAX,|s|put(&mut text,s)));
        let start=names.len();
        if let Some(unit)=u {
            for item in &unit.prebuilt { names.push(put(&mut text,item)); }
        }
        rows.push((start as u64)<<32 | (names.len()-start) as u64);
    }
    let mut edges=vec![0;names.len()];
    let n=admission::ffi::lo_schedule_dependencies(&rows,&names,&text,&mut edges).unwrap();
    assert_eq!(n,edges.len() as u64);
    hit("dependencies");
    rows.chunks_exact(2).map(|row|{
        let a=(row[1]>>32) as usize;
        edges[a..a+row[1] as u32 as usize].iter().map(|&id|id as usize).collect()
    }).collect()
}

pub(super) fn targets(names:Vec<String>)->Vec<String> {
    let mut text=vec![];
    let spans:Vec<_>=names.iter().map(|s|put(&mut text,s)).collect();
    let mut dst=vec![0;names.len()];
    let n=lo_dispatch_targets(&text,&spans,&mut dst).unwrap();
    hit("targets");
    dst[..n as usize].iter().map(|&i|names[i as usize].clone()).collect()
}
