            }
            let info=&mut self.infos[i];
            info.depth=u32::try_from(summary[0]).expect("unchecked include depth");
            info.made=summary[1];
            info.refused=summary[2]!=0;
            let info=&self.infos[i];
            let steps=info.order.iter().flat_map(|step|match step {
                Step::Key(path,_)=>[0,path.len() as u64,0,0],
                Step::Use(u)=>{
                    let (key,target,_)=&info.uses[*u];
                    match *target {
                        None=>[3,0,0,0],
                        Some(t)=>{
                            let inner=&self.infos[t];
                            [if inner.kind==PartKind::Prefab{2}else{1},key.len() as u64,inner.paths.len() as u64,inner.held]
                        }
                    }
                }
            }).collect::<Vec<_>>();
            let mut charge=[0;3];
            if st_k::st_path_charge(&steps,self.held,info.refused,self.seeds.has(Seed::PathsUnbounded),&mut charge).unwrap(){
                let held=self.held+charge[0];
