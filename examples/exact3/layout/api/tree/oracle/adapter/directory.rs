// The directory is a backing allocation. The ABI lends a header and
// one row, so the 56-word stride is never multiplied in u32.
fn slot_page(directory:&mut [u64],index:u32)->(&mut [u64],&mut [u64]){
    let (header,rows)=directory.split_at_mut(24);
    (header,&mut rows[index as usize*56..][..56])
}
impl SimpleTree {
    fn install_node(&mut self, n:TreeNode)->NodeKey {
        let parent=n.parent.map_or(0,|p|u64::from(p.index)+1);
        let mut result=[0;3];
        if self.directory.is_empty(){self.directory.resize(24,0)}
        let tree=alloc::rc::Rc::as_ptr(&self.heap).addr() as u64;
        self.directory[4]=tree;
        self.directory[0]=self.turn.0;
        let link=tree_k::la_tree_slot_page(&self.directory[..24],tree,self.turn.0).unwrap();
        let first=u32::try_from(link.checked_sub(1).expect("node table exhausted")).unwrap();
        let need=24+56*(first as usize+1);
        if self.directory.len()<need {self.directory.resize(need,0)}
        let (header,page)=slot_page(&mut self.directory,first);
        assert!(tree_k::la_tree_page_insert(header,page,first,parent,&mut result).unwrap());
        let [index,generation,grew]=result;
        if grew!=0 {self.slots.push((0,None))}
        self.slots[index as usize]=(generation,Some(Box::new(n)));
        NodeKey{index,generation}
    }
    fn take_node(&mut self,k:NodeKey,undo:bool,grew:bool)->(Box<TreeNode>,[u64;56]){
        let mut row=[0;56];
        if !undo {assert!(tree_k::la_tree_can_recycle(k.generation.into()).unwrap(),"node generation exhausted");}
        self.detach_views(k);
        let (header,page)=slot_page(&mut self.directory,k.index);
        assert!(tree_k::la_tree_page_take(header,page,k.index,k.generation,undo,grew,&mut row).unwrap());
        let slot=&mut self.slots[k.index as usize];
        let node=slot.1.take().unwrap();
        slot.0=page[0] as u32;
        self.slots.truncate(header[1] as usize);
        (node,row)
    }
    fn free_keys(&self)->Vec<u32>{
        let mut link=self.directory.get(2).copied().unwrap_or(0);
        let mut keys=Vec::new();
        while link!=0 {
            assert!(keys.len()<self.slots.len());
            let i=u32::try_from(link-1).unwrap();
            let page=&self.directory[24+i as usize*56..][..56];
            let mut next=[0];
            assert!(tree_k::la_tree_page_next(&self.directory[..24],page,link,&mut next).unwrap());
            keys.push(i);
            link=next[0];
        }
        keys.reverse();
        keys
    }
}

fn slot_image(directory:&[u64],index:u32)->[u64;80] {
    let mut image=[0;80];
    image[..24].copy_from_slice(&directory[..24]);
    image[24..].copy_from_slice(&directory[24+56*index as usize..][..56]);
    image
}
fn return_slot(directory:&mut [u64],index:u32,image:&[u64;80]){
    let (header,page)=slot_page(directory,index);
    header[2]=image[2];
    page.copy_from_slice(&image[24..]);
}
