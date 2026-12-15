        let index=|i:usize|u32::try_from(i).expect("body index");
        let kinds=self.bodies.iter().map(|b|u32::from(b.rigid.motion_kind)).collect::<Vec<_>>();
        let arms=self.rolls.iter().map(|r|r.arm.to_bits()).collect::<Vec<_>>();
        let rows=self.rows.iter().map(|row|{
            let k=row.key;
            let e=row.joint.map(EntityKey::from_entity).unwrap_or_default();
            k::P2RowKey{a:index(row.ids[0]),b:index(row.ids[1]),bucket:row.bucket as u32,
                low:k.low.index,lowgen:k.low.generation,high:k.high.index,highgen:k.high.generation,
                part0:k.low_subshape,part1:k.high_subshape,joint:row.joint.is_some() as u32,
                entity:e.index,generation:e.generation}
        }).collect::<Vec<_>>();
        let sweeps=self.ccd.sweeps.iter().flat_map(|s|s.1.map(index)).collect::<Vec<_>>();
        let n=self.rows.len();
        let mut roots=vec![0;kinds.len()];
        let mut sequence=vec![0;n];
        let mut groups=vec![0;6*n];
        #[cfg(test)]
        let scalar=self.scalar;
        #[cfg(not(test))]
        let scalar=false;
        let schedule=k::p2_arrange(&rows,&sweeps,&kinds,&arms,room,!LANES||scalar,
            &mut roots,&mut sequence,&mut groups).unwrap();
        assert_eq!(schedule.status,0);
        self.roots.clear();
        self.roots.extend(roots.into_iter().map(|v|v as usize));
        self.sequence.clear();
        self.sequence.extend(sequence.into_iter().map(|v|v as usize));
        #[cfg(any(test, physics_lanes_check))]
        if schedule.charge!=0 {
            let counted=std::mem::take(&mut self.sequence);
            self.sort_rows();
            assert!(counted==self.sequence,"the counted row order differs from the sorted order");
            self.sequence=counted;
        }
        self.wide=schedule.wide;
        if schedule.wide {
            self.batch_setups+=1;
            #[cfg(test)]
            { self.solver_visits+=schedule.visits; }
            self.groups.clear();
            for g in groups.chunks_exact(6).take(schedule.groups as usize){
                let lanes=g[1]!=u32::MAX;
                self.groups.push(Group{len:g[0] as u8,lanes,pack:if lanes{g[1]}else{0},
                    rows:std::array::from_fn(|i|g[2+i] as usize)});
            }
        }
