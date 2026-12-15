        let (node,entry)=(Table::Node as u32,<Entry as Side>::TABLE as u32);
        let malformed=||String::from("a published revision names rows it does not hold");
        let children=|at,count:u32| {
            let mut ids=vec![0;r.children.len().min(count as usize)];
            if !k::ce_publish_children(&r.children,at,count,&mut ids).unwrap_or(false){
                return Err(malformed());
            }
            Ok(ids)
        };
        self.roots=children(0,r.header.roots)?;
        for x in &r.removals {
            if x.table==node { self.nodes.add(x.key,None); }
            else if x.table==entry { self.entries.add(x.key,None); }
        }
        for n in &r.nodes {
            let children=children(n.children_offset,n.children_count)?;
            let node=Node{children_offset:0,children_count:0,..*n};
            self.nodes.add(n.key(),Some(Item{node,children}));
        }
        for row in &r.entries {
            let (at,count)=row.text();
            let mut bytes=vec![0;r.utf8.len().min(count as usize)];
            if !k::ce_publish_text(&r.utf8,at,count,&mut bytes).unwrap_or(false){
                return Err(malformed());
            }
            let text=String::from_utf8(bytes).map_err(|_|malformed())?;
            let mut row=*row;
            row.set_text((0,0));
            self.entries.add(row.key(),Some((row,text)));
        }
        Ok(())
