        let index=|i:usize|u32::try_from(i).expect("body index");
        let dynamic=self.bodies.iter().map(|b|u32::from(b.dynamic())).collect::<Vec<_>>();
        let rows=self.rows.iter().flat_map(|row|{
            let k=row.key;
            let e=row.joint.map(EntityKey::from_entity).unwrap_or_default();
            [index(row.ids[0]),index(row.ids[1]),row.bucket as u32,
             k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape,
             row.joint.is_some() as u32,e.index,e.generation]
        }).collect::<Vec<_>>();
        let sweeps=self.ccd.sweeps.iter().flat_map(|s|s.1.map(index)).collect::<Vec<_>>();
        let n=self.rows.len();
        let mut roots=vec![0;dynamic.len()];
        let mut keys=vec![0;rows.len()];
        let mut aux=vec![0;rows.len()];
        let mut scratch=vec![0;4096.max(n+n.max(dynamic.len()))];
        let mut batches=vec![0;2*n+4];
        let mut sequence=vec![0;n];
        let mut groups=vec![0;6*n];
        #[cfg(test)]
        let scalar=self.scalar;
        #[cfg(not(test))]
        let scalar=false;
        let schedule=k::p2_schedule(&rows,&sweeps,&dynamic,room,!LANES||scalar,self.rolls.iter().any(|r|r.arm>0.),
            &mut roots,&mut keys,&mut aux,&mut scratch,&mut batches,&mut sequence,&mut groups).unwrap();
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
