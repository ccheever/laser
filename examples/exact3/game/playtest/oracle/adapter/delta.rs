fn compute_facts_delta(prev:Option<&(Tick,OrderedMap<String,FactValue>)>, now:&OrderedMap<String,FactValue>)->FactsDelta{
    let empty=OrderedMap::new();
    let old=prev.map(|(_,m)|m).unwrap_or(&empty);
    let a:Vec<_>=old.iter().collect();
    let b:Vec<_>=now.iter().collect();
    let mut dst=vec![0;a.len()+b.len()];
    let n=pt::pt_delta(&crate::clock::facts(old),&crate::clock::facts(now),&mut dst).unwrap();
    let mut d=FactsDelta{since_tick:prev.map(|x|x.0),added:vec![],changed:vec![],removed:vec![]};
    for &r in &dst[..n as usize]{
        let i=(r&0x3fffffff) as usize;
        match r>>30{
            0=>d.added.push((b[i].0.clone(),b[i].1.clone())),
            1=>d.changed.push((b[i].0.clone(),old.get(b[i].0).unwrap().clone(),b[i].1.clone())),
            2=>d.removed.push(a[i].0.clone()),
            _=>unreachable!()
        }
    }
    d
}
