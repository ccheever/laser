// The Vec is a loan. Only the K slot module edits its directory links.
// Rust keeps one typed view at each index returned by K for LayoutTree.
impl SimpleTree {
    fn install_node(&mut self, n:TreeNode)->NodeKey {
        let parent=n.parent.map_or(0,|p|p.index+1);
        let mut result=[0;3];
        let need=24+56*(self.slots.len()+1);
        if self.directory.len()<need {
            self.directory.resize(need,0);
        }
        self.directory[4]=alloc::rc::Rc::as_ptr(&self.heap).addr() as u64;
        assert!(tree_k::la_tree_issue(&mut self.directory,self.turn.0,parent,&mut result).unwrap(),
                "node table exhausted");
        let [index,generation,grew]=result;
        if grew!=0 {self.slots.push((0,None))}
        self.slots[index as usize]=(generation,Some(Box::new(n)));
        NodeKey{index,generation}
    }
    fn take_node(&mut self,k:NodeKey,undo:bool,grew:bool)->(Box<TreeNode>,[u64;56]){
        let mut row=[0;56];
        if !undo {assert!(tree_k::la_tree_can_recycle(k.generation.into()).unwrap(),"node generation exhausted");}
        self.detach_views(k);
        assert!(tree_k::la_tree_withdraw(&mut self.directory,k.index,k.generation,undo,grew,&mut row).unwrap());
        let slot=&mut self.slots[k.index as usize];
        let node=slot.1.take().unwrap();
        slot.0=self.directory[24+k.index as usize*56] as u32;
        self.slots.truncate(self.directory[1] as usize);
        (node,row)
    }
    fn free_keys(&self)->Vec<u32>{
        let mut keys=vec![0;self.slots.len()];
        let count=tree_k::la_tree_free_stack(&self.directory,&mut keys).unwrap();
        assert_ne!(count,u32::MAX);
        keys.truncate(count as usize);
        keys
    }
}
