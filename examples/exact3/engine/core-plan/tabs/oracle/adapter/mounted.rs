        let (nodes,tops)=bridge::mounted(self,&rendered);
        let mut plan=vec![0;2*(self.mounted.len()+1)];
        let count=abi::cp_tabs_order(&nodes,&tops,self.parent.0,self.first,&mut plan).unwrap();
        let mut addresses=vec![0;self.mounted.len()];
        for step in plan[..2*count as usize].chunks_exact(2) {
            let parent=step[1].checked_sub(1).map(|p|addresses[p as usize]);
            if step[0]==0 {
                tree.add_rows(blocks,parent.unwrap(),&waiting,reset);
                continue;
            }
            let i=step[0] as usize-1;
            let node=&self.mounted[i];
            let at=tree.0.len();
            addresses[i]=at;
            tree.0.push(Entry{parent,direct:true,..Entry::default()});
            if let Some(p)=parent { tree.0[p].kids.push(at); }
            for (read,body) in &node.reads {
                match exact_core_eval::run(body,p,scope) {
                    Ok(value)=>tree.0[at].read(*read,Some(&value)),
                    Err(e)=>{result=Err(e);break;}
                }
            }
            if result.is_err() {break;}
            if node.node==self.parent && self.root && waiting.contains(ROOT) {
                tree.0[at].waiting=Some(ROOT.to_owned());
            }
        }
