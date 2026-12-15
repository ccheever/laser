include!("post_reference.rs");

fn boot_partitions() {
    let absent=u64::MAX;
    let ins=|op:u8,id:u32|[vec![op], id.to_le_bytes().to_vec()].concat();
    let check=|label:&str, bodies:Vec<Vec<u8>>, vertices:&[usize], resources:&[usize], router:u64, hold:u64| {
        let optional=|v|if v==absent {None} else {Some(v as u32)};
        let d=bodies.len();
        let data=vertices.iter().any(|id|*id>=d);
        let guards=resources.iter().copied().collect::<std::collections::BTreeSet<_>>();
        let mut waits=std::collections::BTreeSet::new();
        let mut pool=Vec::new();
        let mut rows=Vec::new();
        for body in &bodies {
            rows.push(((pool.len() as u64)<<32)|body.len() as u64);
            pool.extend_from_slice(body);
        }
        let mut before=Vec::new();
        let mut after=Vec::new();
        for &id in vertices {
            let post=if id>=d {
                !guards.contains(&(id-d))
            } else if after_guard(&bodies[id],optional(router),optional(hold),&guards,&waits) {
                waits.insert(id);
                true
            } else {false};
            if post {after.push(id as u64);} else {before.push(id as u64);}
        }
        rows.extend(guards.iter().map(|&v|v as u64));
        rows.extend(vertices.iter().map(|&v|v as u64));
        let mut result=vec![before.len() as u64];
        result.extend(before);
        result.extend(after);
        record_bytes(label,91,&pool,&rows,&[data as u64,router,hold,d as u64,guards.len() as u64],0,&result);
    };
    check("boot_empty",vec![],&[],&[],absent,absent);
    for op in [6,7,8,43,45,50,53,56,57,58,59,60] {
        for id in [0u32,1,2,3,u32::MAX] {
            for router in [absent,0, u32::MAX.into()] {
                for hold in [absent,1] {
                    let bodies=vec![ins(6,0),ins(6,1),vec![4,40],
                        [vec![4],ins(op,id),vec![40]].concat(),ins(7,3),ins(7,4)];
                    check(&format!("boot_op_{op}"),bodies,&[6,0,1,8,2,3,7,4,5],&[0,2],router,hold);
                }
            }
        }
    }
    check("boot_cut",vec![vec![6,0],vec![255,6,0,0,0,0],ins(6,0),ins(7,2)],&[0,2,1,3],&[],0,absent);
}
