fn source_groups<'a>(
    name:&'a str,
    roots:&BTreeSet<PathBuf>,
    owners:&BTreeSet<PathBuf>,
)->impl Iterator<Item=&'a Path>{
    let mut data=Vec::new();
    let mut ends=Vec::new();
    let mut flags=Vec::new();
    let mut rows=Vec::new();
    for path in Path::new(name).ancestors(){
        let kind=u8::from(roots.contains(path))|u8::from(owners.contains(path))<<1;
        if kind==0{continue}
        data.extend_from_slice(path.as_os_str().as_encoded_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
        flags.push(kind);
        rows.push(path);
    }
    let pair=ci::at_catalogue_scope(name.as_bytes(),&data,&ends,&flags).unwrap();
    [pair as u32,(pair>>32) as u32].into_iter().filter(|i|*i!=0).map(move|i|rows[i as usize-1])
}

fn catalogue_walk<'a>(id:&'a str,nodes:&BTreeMap<&'a str,&'a Vec<Dependency>>)->Result<Vec<&'a str>>{
    let labels:Vec<_>=nodes.keys().copied().collect();
    let slot=|name:&str|labels.binary_search(&name).map_or(u32::MAX,|i|u32::try_from(i).unwrap());
    let mut edges=Vec::new();
    let mut ends=Vec::new();
    let mut dev=Vec::new();
    for deps in nodes.values(){
        for dep in *deps{
            edges.push(slot(&dep.pkg));
            dev.push(u8::from(dep.dep_kinds.iter().all(|kind|kind.kind.as_deref()==Some("dev"))));
        }
        ends.push(u32::try_from(edges.len()).unwrap());
    }
    let mut order=vec![0;labels.len()];
    let n=ci::at_catalogue_closure(slot(id),&ends,&edges,&dev,&mut order,&mut vec![0;labels.len()]).unwrap();
    if n<=0{return Err("missing archive dependency node".into())}
    Ok(order[..n as usize].iter().map(|i|labels[*i as usize]).collect())
}
