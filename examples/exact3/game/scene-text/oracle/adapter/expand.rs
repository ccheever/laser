            let info=&self.infos[i];
            let edges:Vec<_>=info.uses.iter().flat_map(|(_,target,_)|match *target {
                Some(t)=>{let inner=&self.infos[t];[t as u64,inner.made,inner.depth as u64,inner.refused as u64]}
                None=>[u32::MAX as u64,0,0,0],
            }).collect();
            let mut summary=[0;6];
            let mut faults=vec![0;info.uses.len()];
            let flags=self.seeds.has(Seed::IncludeDepthUnchecked) as u32 | ((self.seeds.has(Seed::ExpansionUnchecked) as u32)<<1);
            let count=st_k::st_expand(info.entities,&edges,flags,&mut summary,&mut faults).unwrap();
            assert_ne!(count,u32::MAX,"invalid include projection");
            self.nodes.set(self.nodes.get()+summary[4]);
            let made=summary[1];
            for &u in &faults[..count as usize]{
                let (key,target,at)=&self.infos[i].uses[u as usize];
                let t=target.unwrap();
                let inner=&self.infos[t];
