path=target/'src/touching.rs'
t=path.read_text()
t=t.replace('    owners: Vec<u64>,','''    owners: Vec<u64>,
    seen_rows: Vec<[u64;2]>,
    keys: Vec<u64>,
    selected: Vec<u64>,
    order: Vec<u32>,''')
t=replace(t,'fn paged_difference(','''        let (mut a,mut b)=(self.pairs(),other.pairs());
        loop {
            let (x,y)=(a.next(),b.next());
            let [l,h]=x.copied().map(words).unwrap_or_default();
            let [u,v]=y.copied().map(words).unwrap_or_default();
            match laser_k::kin_diff(x.is_some(),y.is_some(),l,h,u,v).unwrap() {
                0=>return None,
                1=>{},
                tag=>return Some(difference(x,y,tag))
            }
        }''')
t=t.replace('fn difference(x: Option<&Pair>, y: Option<&Pair>)', 'fn difference(x: Option<&Pair>, y: Option<&Pair>, _tag:u32)')
a=t.index('        let text =',t.index('fn difference('))
b=t.index('        PagedDifference {',a)
t=t[:a]+'''        let text=|pair:Option<&Pair>|{
            let [lo,hi]=pair.copied().map(words).unwrap_or_default();
            let mut dst=[0;48];
            let size=laser_k::kin_pair_text(pair.is_some(),lo,hi,&mut dst).unwrap();
            std::str::from_utf8(&dst[..size as usize]).unwrap().to_string()
        };
'''+t[b:]
a=t.index('        let key = match (x, y)')
b=t.index('        let held =',a)
t=t[:a]+'''        let key=match _tag {2=>x.unwrap(),3=>y.unwrap(),_=>unreachable!()};
'''+t[b:]
a=t.index('    } else if d.seen.is_some()')
b=t.index('    let saved = w.resource::<Touching>();',a)
t=t[:a]+'''    }
    let outside=has(seeds,Seed::TouchingOutsideSaved);
'''+t[b:]
t=t.replace('if outside || d.by_high.as_ref().is_none_or(|b| b.len() != pairs.len()) {','''let plan=laser_k::kin_update(seeds,SOURCED,d.seen.is_some(),fresh,since.is_some(),
        d.by_high.is_some(),pairs.len() as u64,d.by_high.as_ref().map_or(0,|b|b.len() as u64)).unwrap();
    if plan.reset!=0 {d.seen=None;}
    let every=plan.all!=0;
    if plan.rebuild!=0 {''')
t=t.replace('if has(seeds, Seed::ScansPartners) {','if plan.scan!=0 {').replace('if p.low.index == index || p.high.index == index {','if laser_k::kin_partner(word(p.low),word(p.high),index).unwrap() {')
t=t.replace('let every = match has(seeds, Seed::LayeredCandidates) {','let every = match plan.layered!=0 {')
for name,indent in [('looked','    '),('live','    '),('near','        ')]:
    original=f'shared_sort_by_with(&mut d.{name}, &mut d.sort, Ord::cmp);\n{indent}d.{name}.dedup();'
    assert original in t
    to_key='u64::from' if name=='looked' else 'word'
    from_key='value as u32' if name=='looked' else 'entity(value)'
    t=t.replace(original,f'''d.keys.clear();
{indent}d.keys.extend(d.{name}.iter().copied().map({to_key}));
{indent}d.order.resize(d.keys.len(),0);
{indent}d.selected.resize(d.keys.len(),0);
{indent}let n=laser_k::kin_collect(&d.keys,&mut d.order,&mut d.selected).unwrap() as usize;
{indent}d.{name}.clear();
{indent}d.{name}.extend(d.selected[..n].iter().map(|&value|{from_key}));''')
a=t.index('    let mut grows =')
b=t.index('    let early =',a)
t=t[:a]+'''    let mut op=laser_k::KinDelta::default();
    let (mut was,mut now)=(false,false);
    loop {
        op=laser_k::kin_changes(&op,d.tested.as_flattened(),was,now).unwrap();
        let pair=Pair{low:entity(op.low),high:entity(op.high)};
        match op.action {
            0=>break,
            1=>{
                work.bump(2,1);
                now=touches::<SOURCED>(&view,&reader,pair,sources,&d.owners,seeds);
                was=pairs.get(&pair).is_some();
            }
            2=>d.changes.push(Contact::new(pair.low,pair.high,Phase::Began)),
            3=>d.changes.push(Contact::new(pair.low,pair.high,Phase::Ended)),
            _=>unreachable!()
        }
    }
    let grows=op.grows;
'''+t[b:]
t=t.replace('if !d.changes.is_empty() {\n        publish(w, &mut d, most, seeds, &work);','''let mode=laser_k::kin_publish_mode(u32::try_from(d.changes.len()).expect("K change count exceeds u32"),outside,has(seeds,Seed::PublishesWhole),early).unwrap();
    if mode!=0 {
        publish(w,&mut d,most,seeds,&work,mode);''')
t=t.replace('most: usize, seeds: u64, work: &WorkCell) {','most: usize, seeds: u64, work: &WorkCell, mode:u32) {')
t=t.replace('if has(seeds, Seed::TouchingOutsideSaved) {\n        for c','if mode&4!=0 {\n        for c')
t=t.replace('if has(seeds, Seed::BoundPerChange) {','if mode&3==3 {').replace('} else if whole {','} else if mode&3==2 {')
t=t.replace('if c.phase == Phase::Began && len >= most {\n            refuse(len + 1, most);','''let n=laser_k::kin_each_limit(len as u64,most as u64,c.phase==Phase::Began).unwrap();
        if n!=0 {
            refuse(n as usize,most);''')
a=t.index('fn touches<const SOURCED: bool>')
t=t[:a]+t[a:].replace('    seeds: u64,','    owners:&[u64], seeds: u64,',1)
t=replace(t,'fn touches<const SOURCED: bool>', '''    let owners=if SOURCED {owners} else {&[]};
    let paired=pairing(r,pair.low,pair.high,seeds);
    let mut request=laser_k::KinQuery::default();
    let mut overlap=false;
    loop {
        request=laser_k::kin_query(request,owners,word(pair.low),word(pair.high),paired,overlap).unwrap();
        overlap=match request.action {
            0=>return false,
            1=>view.placed(pair.low).zip(view.placed(pair.high)).is_some_and(|(a,b)|overlaps(&a,&b)),
            2=>{
                let other=entity(request.other);
                let s=sources[request.slot as usize];
                sensing(r,other,s) && view.placed(other).is_some_and(|p|s.overlaps(&p))
            },
            3=>return true,
            _=>unreachable!()
        };
    }''')
t=t.replace('let gone = |s: &Seen| !kept && s.rank >= of(s.owner, sources);','let gone=|s:&Seen|laser_k::kin_gone(&d.owners,word(s.owner),u32::try_from(s.rank).expect("K source rank exceeds u32"),by_owner,kept).unwrap();')
t=t.replace('    for (i, s) in sources.iter().enumerate() {','''    d.seen_rows.clear();
    d.seen_rows.extend(list(&d.seen).iter().map(|s|[word(s.owner),s.rank as u64]));
    for (i, s) in sources.iter().enumerate() {''')
t=t.replace('let at = all.iter().position(|x| x.owner == owner && x.rank == rank);','''let slot=laser_k::kin_find_seen(d.seen_rows.as_flattened(),word(owner),u32::try_from(rank).expect("K source rank exceeds u32")).unwrap() as usize;
        let at=all.get(slot).map(|_|slot);''')
t=t.replace('.filter(|x| x.on == on || kept)', '.filter(|x|laser_k::kin_remember(x.on==on,kept,x.held.is_some()).unwrap())')
a=t.index('        let keep=laser_k::kin_seen(')
b=t.index('\n    }\n}',a)
t=t[:a]+'''        let action=laser_k::kin_observed(at.is_some(),kept,was.is_some_and(|x|x.on==on),was.is_some_and(same)).unwrap();
        let seen=Seen{owner,rank,on,held};
        match action {
            0=>{},
            1=>list_mut(&mut d.seen)[slot]=seen,
            2=>{
                list_mut(&mut d.seen).push(seen);
                d.seen_rows.push([word(owner),rank as u64]);
            },
            _=>unreachable!()
        }'''+t[b:]
t=t.replace('if seen.as_mut().and_then(Rc::get_mut).is_none() {','if laser_k::kin_seen_edit(seen.as_mut().and_then(Rc::get_mut).is_some(),seen.is_some()).unwrap()!=0 {')
path.write_text(t)
t=replace(t,'fn encode(&self, w:', '''        let mut dst=[0;16];
        let used=laser_k::kin_pair_count(self.0.len() as u64,&mut dst).unwrap();
        assert_ne!(used,0,"a length fits in 32 bits");
        w.raw(&dst[..used as usize]);
        for (p,_) in self.0.iter() {
            let n=laser_k::kin_pair_bytes(word(p.low),word(p.high),&mut dst).unwrap();
            w.raw(&dst[..n as usize]);
        }''')
t=replace(t,'fn decode(r:', '''        let mut out=PagedMap::new();
        let mut last=None;
        for _ in 0..r.count()? {
            let at=r.position();
            let key=Pair::decode(r)?;
            let [a,b]=last.map(words).unwrap_or_default();
            if !laser_k::kin_map_entry(last.is_some(),a,b,word(key.low),word(key.high)).unwrap(){
                return Err(DecodeError::Invalid{at,what:"paged keys must be unique and ascending; save the map in key order"});
            }
            out.insert(key,());
            last=Some(key);
        }
        Ok(Pairs(out))''')
path.write_text(t)
# Core performs the page operations in the order returned by K.
a=t.index('        #[cfg(debug_assertions)]\n        if plan.scan')
b=t.index('    }\n    drop(saved)',a)
t=t[:a]+'''        let mut op=0;
        loop {
            op=laser_k::kin_range(plan.scan!=0,op).unwrap();
            match op {
                0=>break,
                1=>for (p,_) in pairs.range(&Pair::default()) {
                    work.bump(1,1);
                    if laser_k::kin_partner(word(p.low),word(p.high),index).unwrap() {
                        d.tested.push(words(*p));
                    }
                },
                2=>each(pairs,index,&work,|p|d.tested.push(words(p))),
                3=>each(by_high,index,&work,|p|d.tested.push(words(p.swapped()))),
                _=>unreachable!()
            }
        }
'''+t[b:]
t=replace(t,'fn apply(','''    let e=laser_k::kin_edit(word(pair.low),word(pair.high),phase==Phase::Began,reverse).unwrap();
    let p=Pair{low:entity(e.first),high:entity(e.second)};
    match e.action {
        1=>{map.insert(p,());}
        2=>{map.remove(&p);}
        _=>unreachable!()
    }''')
t=t.replace('pair: Pair, phase: Phase) {','pair: Pair, phase: Phase, reverse:bool) {')
a=t.index('    let mut saved = w.resource_mut::<Touching>();',t.index('fn publish('))
b=t.index('    let _ = most;',a)
t=t[:a]+'''    let mut saved=w.resource_mut::<Touching>();
    work.bump(3,d.changes.len() as u64);
    let mut pass=laser_k::kin_pages(mode,0).unwrap();
    let write=|map:&mut PagedMap<Pair,()>,reverse| {
        for c in &d.changes {
            apply(map,Pair::of(c.low,c.high),c.phase,reverse);
        }
    };
    if pass==1 {
        write(d.outside.get_or_insert_with(PagedMap::new),false);
        pass=laser_k::kin_pages(mode,pass).unwrap();
    }
    match pass {
        2=>{
            write(&mut saved.pairs,false);
            work.bump(4,published(0));
        }
        3=>{
            let mut all=PagedMap::new();
            for (p,_) in saved.pairs.range(&Pair::default()) {all.insert(*p,());}
            write(&mut all,false);
            work.bump(4,published(all.len() as u64));
            saved.pairs=Pairs(all);
        }
        4=>{
            drop(saved);
            #[cfg(debug_assertions)]
            publish_each(w,&d.changes,most);
        }
        _=>unreachable!()
    }
    if laser_k::kin_pages(mode,pass).unwrap()==5 {
        write(d.by_high.get_or_insert_with(PagedMap::new),true);
    }
'''+t[b:]
t=t.replace('            c.phase,\n        );','            c.phase,false,\n        );')
# The outside table is a fault-injection service only present in debug.
t=t.replace('    if pass==1 {','    #[cfg(debug_assertions)]\n    if pass==1 {')
path.write_text(t)
