    pub(super) fn wake_support(&mut self){
        Self::sort_indices(&mut self.walk);
        for &root in &self.walk{
            let children=self.children(root);
            let mut ids=vec![0;children.len()+1];
            let n=kp::p3_family(root,0,0,&children,&mut ids).unwrap();
            for &id in &ids[..n as usize]{
                if let Some(p)=self.slots[id as usize].as_mut(){p.body.endpoint_moves=true;}
            }
        }
    }
    pub(super) fn retain_support(&self,old:&mut Vec<u32>,repair:bool,rebuild:bool){
        let rows:Vec<_>=old.iter().map(|&id|{
            let p=self.get(id);
            kp::P3SupportRow{root:p.map_or(0,|q|joint_key(q.body.id)),id,indexed:p.is_some() as u32,
                incident:self.incident(id).next().is_some() as u32,held:p.is_some_and(|q|self.held(&q.body)) as u32}
        }).collect();
        let holds:Vec<_>=self.holds.iter().map(|&e|joint_key(EntityKey::from_entity(e))).collect();
        let mut result=vec![0;rows.len()];
        let n=kp::p3_support_filter(&rows,rows.len().try_into().unwrap(),&holds,repair,rebuild,&mut result).unwrap();
        old.clear();
        old.extend_from_slice(&result[..n as usize]);
    }
