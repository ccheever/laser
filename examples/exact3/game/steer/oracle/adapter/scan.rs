    let mut totals=[0u64;2];
    let mut slots=Vec::new();
    let mut indices=Vec::new();
    let mut distances=Vec::new();
    let mut keys=Vec::new();
    let mut rank=Vec::new();
    let mut order=Vec::new();
    let plane=rule.limits.effective_plane();
    for (i,(&entity,&from)) in movers.iter().zip(poses).enumerate() {
        slots.clear();
        indices.clear();
        distances.clear();
        let fw=from.translation;
        for (j,(&other,pose)) in movers.iter().zip(poses).enumerate() {
            if i==j {continue;}
            slots.push(j);
            indices.push(other.index);
            let v=pose.translation;
            distances.push(port_ffi::st_distance(&[v.x,v.y,v.z,fw.x,fw.y,fw.z].map(f32::to_bits)).unwrap());
        }
        keys.resize(slots.len(),0);
        rank.resize(slots.len(),0);
        order.resize(slots.len(),0);
        let n=port_ffi::st_scan(&indices,&distances,rule.radius.to_bits(),rule.max_neighbours as u64,
            &mut keys,&mut rank,&mut order).unwrap() as usize;
        assert!(port_ffi::st_work(&mut totals,slots.len() as u64,n as u64).unwrap(),"attempt to add with overflow");
        let chosen=rank[..n].iter().map(|&k| {
            let j=slots[k as usize];
            (movers[j],poses[j],forward_of(poses[j].rotation,plane))
        });
        out[i]=steer_one(entity,from,forward_of(from.rotation,plane),chosen,rule);
    }
    (totals[0],totals[1])
