// Resource payloads do not move with the AVL nodes. K returns the slot
// to lend or retire. Keys are packed according to the parent table.
#[derive(Clone)]
struct ResourceIndex<V> {
    tree: crate::rc_native::GDTree,
    nodes:Vec<u64>,
    values:Vec<Option<V>>,
}
impl<V> Default for ResourceIndex<V> {
    fn default()->Self {
        Self { tree:k::rc_index_new().unwrap(),nodes:Vec::new(),values:Vec::new() }
    }
}
impl<V> ResourceIndex<V> {
    fn at(&self,key:u64)->Option<usize>{
        let n=k::rc_device_row(&self.tree,&self.nodes,key).unwrap();
        (n!=u32::MAX).then_some(n as usize)
    }
    fn get(&self,key:u64)->Option<&V>{self.values[self.at(key)?].as_ref()}
    fn get_mut(&mut self,key:u64)->Option<&mut V>{
        let n=self.at(key)?;
        self.values[n].as_mut()
    }
    fn put(&mut self,key:u64,value:V)->Option<V>{
        let need=k::rc_index_need(&self.tree).unwrap();
        assert_ne!(need,u64::MAX);
        self.nodes.resize((need>>32) as usize,0);
        self.values.resize_with(need as u32 as usize,||None);
        self.tree=k::rc_device_slot(&self.tree,&mut self.nodes,key,true).unwrap();
        assert_eq!(self.tree.code,0);
        self.values[self.tree.old as usize].replace(value)
    }
    fn remove(&mut self,key:u64)->Option<V>{
        self.tree=k::rc_device_slot(&self.tree,&mut self.nodes,key,false).unwrap();
        assert_eq!(self.tree.code,0);
        if !self.tree.found {return None}
        self.values[self.tree.old as usize].take()
    }
}
