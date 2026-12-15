        let mut ends=Vec::with_capacity(self.infos.len());
        let mut edges=Vec::new();
        for part in &self.infos{
            edges.extend(part.uses.iter().map(|item|item.1.map_or(u32::MAX,|i|u32::try_from(i).expect("part index exceeds ABI"))));
            ends.push(u32::try_from(edges.len()).expect("include count exceeds ABI"));
        }
        let mut out=vec![0;ends.len()+edges.len().min(16)*10];
        let mut work=[0];
        let n=loop {
            let n=st_k::st_cycles(&ends,&edges,self.seeds.has(Seed::ChainCollected),&mut out,&mut work).unwrap();
            if n!=-1{break usize::try_from(n).unwrap()}
            out.resize(out.len()*2,0);
        };
        self.nodes.set(self.nodes.get()+work[0]);
        let post=out[..ends.len()].iter().map(|x|*x as usize).collect();
        let mut records=out[ends.len()..n].iter().map(|i|*i as usize);
        let mut found=vec![];
        while let Some(i)=records.next(){
            let u=records.next().unwrap();
            let whole=records.next().unwrap();
            let count=if whole>8{6}else{whole-1};
            let mut names=records.by_ref().take(count).map(|j|self.infos[j].name.as_str()).collect::<Vec<_>>();
            names.push(names[0]);
            found.push((i,u,chain(&names,whole)));
        }
