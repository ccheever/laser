
pub fn harvest_pages() {
    let mut set=SparseSlots::default();
    let base=INSTANCE+3*4096;
    for (lo,request,add) in [
        (133,1,false),(133,1,true),(130,6,true),(130,6,true),(134,2,false),
        (63,68,true),(0,1,true),(1,62,true),(4095,50,true),(84,1,false),
        (0,85,false),(85,4000,true),(130,25,false),(0,4096,false),
        (0,4096,true),(32,1,false),(32,1,true),(63,4033,false),
        (0,63,false),(4031,70,true),(4094,8,false),(4031,63,false)
    ] {
        let start=base+lo;
        let len=request.min(4096-lo);
        let was=set.len;
        let delta=set.update_run(start,len,add);
        let mut row=vec![start,request,add as u32,delta as u32,set.len as u32,
                         set.contains(start) as u32, set.contains(start+len-1) as u32];
        for one in [false,true] {
            let (first,count)=set.pop(one).unwrap_or_default();
            row.extend([first,count]);
            if count>0 {set.update_run(first,count,true);}
        }
        row.push(if was==0 && !add {0} else {lo+len});
        super::words("pages",&row);
    }
    let mut digest=0u64;
    let mut seed=29u32;
    for i in 0..2048 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let slot=(seed%100000)|(seed&INSTANCE);
        let len=(seed>>18)%8501;
        let delta=set.update_run(slot,len,i%3!=1);
        if i%11==0 {set.drop_entities();}
        let (first,count)=set.pop(i%4==0).unwrap_or_default();
        for value in [delta as u64,set.len as u64,first as u64,count as u64,set.contains(slot) as u64,set.lookups.get()] {
            digest=digest.wrapping_mul(1099511628211)^value;
        }
    }
    super::words("stream",&[digest as u32,(digest>>32) as u32]);
}

pub fn harvest_runs() {
    // Carry the exact holes from single allocations into the first run.
    let mut slots=Slots::default();
    let mut live=Vec::new();
    let mut seed=83u32;
    let mut digest=0u64;
    for i in 0..8192 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let (op,first,n)=if !live.is_empty() && ((i>16 && seed%11<5) || i==17 || i==19) {
            let (first,n)=live.swap_remove(seed as usize%live.len());
            slots.give(first,n);
            (0,first,n)
        } else if i<30 || seed&1==0 {
            let first=slots.single();
            live.push((first,1));
            (1,first,1)
        } else {
            let n=2+(seed>>9)%9;
            let first=slots.run(n);
            live.push((first,n));
            (2,first,n)
        };
        let searches=slots.many.as_ref().map_or(0,|m|m.allocator.searches);
        let row=[op,first,n,slots.high(),slots.many.is_some() as u32,searches as u32];
        if i<120 {super::words("runs",&row);}
        for word in row { digest=digest.wrapping_mul(1099511628211)^u64::from(word); }
    }
    for (first,n) in live {slots.give(first,n);}
    assert_eq!(slots.high(),0);
    super::words("stream",&[digest as u32,(digest>>32) as u32]);
}

fn pose_words(p:Pose)->[u32;10] {
    let (t,q,s)=(p.translation,p.rotation,p.scale);
    [t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits)
}

pub fn harvest_endpoints(){
    let poses=Poses::default();
    let mut pairs=ticks().to_vec();
    for q in [
        Quat{x:-0.0,y:0.0,z:0.0,w:1.0},
        Quat{x:0.,y:0.,z:0.,w:0.},
        Quat{x:0.1,y:0.2,z:-0.3,w:-0.8},
        Quat{x:-3.,y:8.,z:4.,w:-1.},
        Quat{x:0.,y:0.,z:0.,w:-1.},
    ] {
        let a=Pose{translation:Vec3::new(-0.,3.,-1e-22),rotation:q,scale:Vec3::new(0.,1.5,4.)};
        pairs.push((a,Pose::IDENTITY));
    }
    for (a,b) in pairs {
        for phase in [0.0f32,1.0,0.125,0.5,0.875] {
            let mut row=vec![phase.to_bits()];
            for p in [a,b,poses.admit(a),mix(a,b,phase)] {row.extend(pose_words(p));}
            super::words("endpoints",&row);
        }
    }
    let bytes=[0x80000000u32,0xff80a777,1,2,3,4,5,6,7,8,9].map(u32::to_le_bytes);
    for n in [0,3,4,25,39,40,41,44] {
        let p=decode(&bytes.as_flattened()[..n]);
        let mut row=vec![n as u32];
        for word in bytes { row.push(u32::from_le_bytes(word)); }
        row.extend(pose_words(p));
        for w in encode(&p).chunks_exact(4) { row.push(u32::from_le_bytes(w.try_into().unwrap())); }
        super::words("codec",&row);
    }
}

pub fn harvest_generations(){
    for now in [0,1] {
        for first in [false,true] {
            for breaks in [false,true] {
                for (slot,count) in [(1,1),(INSTANCE+1,1),(63,2),(4095,4097)] {
                    if first && count!=1 {continue}
                    let mut g=Generations::default();
                    if now==1 {g.turn();}
                    if first {g.fresh.update_run(slot,1,true);}
                    let mut pose=Pose::IDENTITY;
                    pose.translation.x=3.0;
                    let n=if count==1 {g.write(slot,&pose,breaks)}else{
                        g.write_entity_run(slot,count,breaks,|dst|{
                            for item in dst.chunks_exact_mut(40){item.copy_from_slice(&encode(&pose));}
                        })
                    };
                    let (a,b)=g.pair(slot);
                    let row=[now,slot,count,first as u32,breaks as u32,n as u32,g.moving() as u32,
                             g.set_visits as u32,g.mirror_writes as u32,a.translation.x.to_bits(),b.translation.x.to_bits()];
                    super::words("generation",&row);
                }
            }
        }
    }

    let mut p=Poses::default();
    let key=(Some(ViewId(7)),Owner::Entity(exact_game_core::Entity{index:7,generation:1}));
    let mut digest=0u64;
    let mut feed=|word:u64|{digest=digest.wrapping_mul(1099511628211)^word;};
    let mut seed=17u32;
    for frame in 0..512u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if frame%3!=0{p.turn();}
        let slot=p.instances.acquire(&key);
        assert_eq!(p.instances.acquire(&key),slot);
        let run=p.instances.take_run(3,frame,0xabcdef015ab);
        assert!(p.instances.named(run).is_some());
        for other in [PoseRange{owner:frame+1,..run},PoseRange{generation:run.generation+1,..run},
             PoseRange{len:1,..run},PoseRange{renderer:0,..run}]{
            assert!(p.instances.named(other).is_none());
        }
        let mut pose=Pose::IDENTITY;
        pose.translation.x=frame as f32+0.25;
        feed(u64::from(p.latest(slot).translation.x.to_bits()));
        if frame%7!=0 {feed(p.write(slot,&pose,false));}
        feed(p.write(run.first+1,&pose,frame%2==1));
        let at=seed%8192;
        feed(p.write(at,&pose,frame%7==2));
        feed(p.write_entity_run(4093,8,frame%5==0,|bytes|{
            for part in bytes.chunks_exact_mut(40){part.copy_from_slice(&encode(&pose));}
        }));
        for id in [slot,run.first,run.first+1,at,4094,4099]{
            feed(u64::from(p.latest(id).translation.x.to_bits()));
            let (a,b)=p.pair(id);
            feed(u64::from(a.translation.x.to_bits()));
            feed(u64::from(b.translation.x.to_bits()));
        }
        feed(p.finish(frame%23==0,frame%11==0));
        feed(p.holds(at) as u64);
        feed(p.moving() as u64);
        feed(p.now() as u64);
        let c=p.counters();
        for n in [c.0,c.1,c.2]{feed(n);}
        p.instances.give_run(run);
        p.instances.release(&key);
        assert_eq!(p.slot(&key),Some(slot));
        p.instances.release(&key);
        assert_eq!(p.slot(&key),None);
        if frame%61==23 {p.forget_entities();p.cover(16);}
    }
    super::words("stream",&[digest as u32,(digest>>32) as u32]);
}

pub fn harvest_index(){
    let mut values=exact_game_core::data::KeyMap::<u32,u32>::new();
    let mut seed=149u32;
    let mut len=0u32;
    for i in 0..196 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let (insert,key)=if i<40{(true,2*i)} else if i<80{(false,(i-40)*2)} else {
            (seed%7>2,(seed>>10)%19)
        };
        let prior=values.get(key).copied().unwrap_or_default();
        if insert {
            if prior==0{len+=1;}
            values.set(key,i+1);
        }else {
            if prior!=0{len-=1;}
            values.erase(key);
        }
        let (first,value)=values.first_key_value().map_or((u32::MAX,0),|(k,x)|(k,*x));
        let sample=(seed>>8)%27;
        super::words("index",&[insert as u32,key,prior,len,first,value,sample,values.get(sample).copied().unwrap_or_default()]);
    }
}

pub fn harvest_owners(){
    // Same digest, different canonical key. Restore the second binding
    // after freeing the first and exercise scope zero and u32::MAX.
    let mut slots=Instances::default();
    let mut keys=Vec::new();
    for scope in [None,Some(ViewId(0)),Some(ViewId(u32::MAX))] {
        for raw in [0x570d50e01cbd113au64,0xf572bdbfa75ddf14] {
            keys.push((scope, Owner::Instance {scope:(2,3),key:std::rc::Rc::from(raw.to_le_bytes().as_slice())}));
        }
        keys.push((scope, Owner::Entity(exact_game_core::Entity{index:2,generation:3})));
    }
    let mut digest=0u64;
    let mut feed=|x:u32|{digest=digest.wrapping_mul(1099511628211)^u64::from(x);};
    for round in 0..32 {
        for key in &keys {
            feed(slots.acquire(key));
            feed(slots.acquire(key));
            slots.release(key);
        }
        feed(slots.taken().len() as u32);
        for j in 0..keys.len() {
            let key=&keys[(j+round)%keys.len()];
            slots.release(key);
            slots.release(key);
            for other in &keys {feed(slots.slot(other).unwrap_or(u32::MAX));}
        }
    }
    super::words("stream",&[digest as u32,(digest>>32) as u32]);
}

pub fn harvest_sparse(){
    let mut pages=SparseSlots::default();
    for (start,n,op) in [
        (45,1,0),(40,2,1),(77777,1,0),(4094,4099,1),(INSTANCE,2,1),
        (INSTANCE+4095,2,1),(4096,4096,0),(0,0,2),
        (4095,2,1),(0,3,1),(INSTANCE,4097,0),(0,0,2),
        (0xffffefff,4096,1),(0xffffefff,4096,0),(8192,0,1),
        (4095,8193,1),(4095,8193,1),(4096,4,0),(0,0,2)
    ] {
        pages.lookups.set(0);
        let before=pages.len;
        let changed=if op==2 {pages.drop_entities();before-pages.len}
                    else {pages.update_run(start,n,op==1)};
        let lookups=pages.lookups.get();
        let total=pages.len;
        let has=pages.contains(start);
        let (first,count)=pages.pop(false).unwrap_or_default();
        if count!=0 {pages.update_run(first,count,true);}
        super::words("sparse",&[start,n,op,changed as u32,total as u32,lookups as u32,has as u32,first,count]);
    }
}

pub fn harvest_scope(){
    for scope in [false,true] {
        for raw in [0,1,2,0x80000000,0xffffffff,0x100000000,0x100000001,u64::MAX] {
            let (present,id,packed)=if scope{
                let s=ScopeKey::unpack(raw);
                (s.0.is_some(),s.0.map_or(0,|v|v.0),s.pack())
            }else{
                let v=ViewKey::unpack(raw);
                (true,v.0.0,v.pack())
            };
            super::words("scope",&[scope as u32,raw as u32,(raw>>32) as u32,present as u32,id,packed as u32,(packed>>32) as u32]);
        }
    }
}

pub fn harvest_leases() {
    let mut p=Instances::default();
    for (n,owner,renderer) in [(1,0,0),(4097,4,0x1234_5678_ffff_ffff),(3,u32::MAX,u64::MAX)] {
        let generation=p.generation;
        let r=p.take_run(n,owner,renderer);
        super::words("leases",&[r.first & !INSTANCE,n,generation,owner,renderer as u32,(renderer>>32) as u32,
            r.first,r.len,r.generation,r.owner,r.renderer as u32,(r.renderer>>32) as u32]);
        assert!(p.named(r).is_some());
        p.give_run(r);
        assert!(p.named(r).is_none());
    }
}

// Release and re-acquire before notification. A physical slot can occur
// more than once in the outstanding queue and each name must survive.
pub fn harvest_claims() {
    let key=|i| (None,Owner::Entity(exact_game_core::Entity{index:i,generation:2}));
    let mut p=Instances::default();
    for (op,name) in [(1,1),(1,1),(2,1),(2,1),(1,2),(1,1),(2,2),(3,0),(3,0),
                      (1,3),(1,2),(3,0),(2,1),(2,3),(2,2),(1,4),(2,4),(3,0)] {
        let mut row=vec![op,name,0,0];
        match op {
            1=>row[2]=p.acquire(&key(name)),
            2=>{p.release(&key(name));row[2]=p.slot(&key(name)).unwrap_or(u32::MAX);},
            _=>{
                let taken=p.taken();
                row[3]=taken.len() as u32;
                for (_,owner) in taken {
                    let Owner::Entity(e)=owner else {unreachable!()};
                    row.push(e.index);
                }
            }
        }
        row.resize(7,0);
        super::words("claims",&row);
    }
}
