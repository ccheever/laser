        fn intern<T:Eq+std::hash::Hash>(map:&mut std::collections::HashMap<T,u32>,x:T)->u32{
            let n=u32::try_from(map.len()+1).unwrap();
            *map.entry(x).or_insert(n)
        }
        fn number(n:Option<u32>)->u64{n.map_or(0,|n|n as u64+1)}
        let mut labels=std::collections::HashMap::new();
        let mut lists=std::collections::HashMap::new();
        let nodes=scene.iter().map(|(node,parent)|k::SesSelectNode{
            site:node.site,number:number(node.node),parent:number(*parent),component:number(node.use_id),
            keys:node.keys.as_ref().map_or(0,|keys|intern(&mut lists,keys)),
            label:node.test_id.as_ref().map_or(0,|id|intern(&mut labels,id)),
        }).collect::<Vec<_>>();
        let (keys,place,component)=if let Some(target)=target{
            let (tag,label,number)=match target{
                Target::Node(n)=>(1,0,number(Some(*n))),
                Target::TestId(id)=>(0,intern(&mut labels,id),0),
                Target::Point(_)=>(2,0,0),
            };
            let index=k::ses_select_target(&nodes,tag,label,number).unwrap();
            match index {
                -1=>return Ok(Selection::Absent{reason:Absence::Ambiguous}),
                0=>return Ok(Selection::Absent{reason:Absence::NotMounted}),
                _=>{}
            }
            let picked=nodes[index as usize-1];
            let at=table.get(0,picked.site).ok_or("node has no authored site; open a development build")?;
            let [start,end]=at.range;
            (picked.keys,Place{file:at.path.clone(),start,end},picked.component)
        }else{
            let held=held.unwrap();
            (intern(&mut lists,&held.keys),held.place.clone(),number(use_id))
        };
        let mut places=std::collections::HashMap::new();
        let ticket=intern(&mut places,(&place.file,[place.start,place.end]));
        let locations=table.node_locations().map(|(site,at)|k::SesSelectLocation{
            site,place:intern(&mut places,(&at.path,at.range)),
        }).collect::<Vec<_>>();
        let mut work=[0;2];
        let result=k::ses_select_node(&nodes,&locations,ticket,keys,component,&mut work).unwrap();
        #[cfg(test)]
        for (dimension,n) in work.into_iter().enumerate(){
            for _ in 0..n {self.count_selection_work(dimension)}
        }
        let node=match result {
            0=>return Ok(Selection::Absent{reason:Absence::NotMounted}),
            -1=>return Ok(Selection::Absent{reason:Absence::Ambiguous}),
            -2=>return Err("the selected node has no row keys; reopen the app".into()),
            -3=>return Err("the node has no mounted identity; rebuild with development sites".into()),
            -4=>return Err("selection storage exhausted".into()),
            i=>scene.into_iter().nth(i as usize-1).unwrap().0,
        };
