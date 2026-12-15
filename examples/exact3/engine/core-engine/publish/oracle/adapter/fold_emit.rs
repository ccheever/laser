        let mut removals=Vec::new();
        let mut items=Vec::new();
        let mut rows=Sides::default();
        #[cfg(test)] let forgets=self.forgets;
        #[cfg(not(test))] let forgets=false;
        let held:Vec<_>=folded.nodes.keys.iter().filter_map(|&key|snapshot.item(key as u32).map(|i|i.node.key())).collect();
        folded.nodes.apply(&held,Table::Node,&mut removals,|_,item|items.push(item),forgets)?;
        let held:Vec<_>=snapshot.entries().iter().map(|(e,_)|e.key()).collect();
        folded.entries.apply(&held,<Entry as Side>::TABLE,&mut removals,|key,row|{
            <Entry as Side>::of_mut(&mut rows).insert(key,row);
        },false)?;
