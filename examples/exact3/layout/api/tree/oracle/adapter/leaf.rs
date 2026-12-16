
// The stock leaf provider lends get/set. Its private saved Vec is unused.
// Only K owns undo depth, identity checks and source lifetime decisions.
type SourceView=alloc::rc::Rc<dyn crate::MeasureLeaf>;
struct JournalLeaves {
    owner:TreeHeapOwner,
    provider:Box<dyn crate::leaf::LeafTable>,
    tree:u64,
    stack:Vec<u64>,
    refs:Vec<u32>,
    views:Vec<Option<SourceView>>,
}
fn leaf_state(value:Option<Option<&SourceView>>)->u32 {
    match value {None=>0,Some(None)=>1,Some(Some(_))=>2}
}
impl crate::leaf::LeafTable for JournalLeaves {
    fn get(&self,k:NodeKey)->Option<Option<&SourceView>> {self.provider.get(k)}
    fn set(&mut self,k:NodeKey,v:Option<Option<SourceView>>) {self.provider.set(k,v)}
    fn save(&mut self,k:NodeKey)->bool {
        let i=self.stack[0] as usize;
        if self.stack.len()<5+4*i {
            self.stack.resize(5+4*i,0);
            self.refs.resize(i+2,0);
            self.views.push(None);
        }
        let current=self.provider.get(k);
        let answer=match tree_k::la_tree_leaf_save(&mut self.stack,&mut self.refs,self.tree,k.index,
                k.generation,leaf_state(current)).unwrap() {
            1=>false,
            2=>{self.views[i]=None;true}
            3=>{self.views[i]=current.unwrap().cloned();true}
            _=>unreachable!()
        };
        self.owner.borrow_mut().depth=self.stack[0] as u32;
        answer
    }
    fn restore(&mut self,k:NodeKey,member:bool) {
        let state=leaf_state(self.provider.get(k));
        let answer=match tree_k::la_tree_leaf_pop(&mut self.stack,&mut self.refs,self.tree,k.index,
                k.generation,member,false,state).unwrap() {
            2=>self.provider.set(k,None),
            4=>self.provider.set(k,Some(self.views[self.stack[0] as usize].take())),
            _=>unreachable!()
        };
        self.owner.borrow_mut().depth=self.stack[0] as u32;
        answer
    }
    fn retire_saved(&mut self)->bool {
        let answer=match tree_k::la_tree_leaf_pop(&mut self.stack,&mut self.refs,self.tree,0,0,true,true,0).unwrap() {
            5=>{self.views[self.stack[0] as usize]=None;true}
            6=>false,
            _=>unreachable!()
        };
        self.owner.borrow_mut().depth=self.stack[0] as u32;
        answer
    }
    fn clear_saved(&mut self,keep:usize) {
        while self.retire_saved() {}
        if self.views.capacity()>keep {
            self.views=Vec::new();
            self.stack=vec![0];
            self.refs=vec![0];
        }
    }
}
impl SimpleTree {
    fn journal_leaves(&mut self){
        if !self.has_journal {
            if let Some(provider)=self.leaves.take(){
                self.leaves=Some(Box::new(JournalLeaves {
                    provider,owner:self.heap.clone(),tree:self.directory[4],stack:vec![0],refs:vec![0],views:Vec::new(),
                }));
                self.has_journal=true;
            }
        }
    }
}
