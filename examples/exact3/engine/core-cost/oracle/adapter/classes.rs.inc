impl Identities {
    fn see(&mut self, t: &Tables) -> Vec<u32> {
        let n=t.items.len();
        let mut items=Vec::with_capacity(n*3);
        let mut children=vec![];
        for item in &t.items {
            items.extend([item.node.node,children.len() as u32,item.children.len() as u32]);
            children.extend_from_slice(&item.children);
        }
        let mut history=vec![0;self.0.len()+n];
        for (&raw,&ordinal) in &self.0 {history[ordinal as usize-1]=raw;}
        let mut order=vec![0;n];
        let mut map=vec![0;4*history.len()];
        let result=crate::k::cc_preorder(&t.roots,&items,&children,self.0.len() as u32,&mut history,&mut map,&mut vec![0;4*n],&mut vec![0;n],&mut order).unwrap();
        assert_ne!(result,u64::MAX,"invalid frame");
        for (i,&id) in history[..(result>>32) as usize].iter().enumerate(){self.0.insert(id,i as u32+1);}
        order.truncate(result as u32 as usize);
        self.1=map;
        order
    }
}
