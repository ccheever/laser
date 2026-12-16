// The job API requires typed, borrowed Rust values. Keep a displaced
// view only when the K heap says another hold still owns it.
enum TreeView {
    Box(alloc::rc::Rc<BoxStyle>),
    Style(alloc::rc::Rc<TextStyle>),
    Text(alloc::rc::Rc<StoredText>),
}
#[derive(Default)]
struct TreeHeap {
    words:Vec<u64>,
    views:alloc::collections::BTreeMap<u32,TreeView>,
}
type TreeHeapOwner=alloc::rc::Rc<core::cell::RefCell<TreeHeap>>;
struct HeldFields { owner:TreeHeapOwner, turn:Epoch, wire:[u64;9] }
impl Drop for HeldFields {
    fn drop(&mut self){
        let mut heap=self.owner.borrow_mut();
        let mut freed=[0;3];
        let id=alloc::rc::Rc::as_ptr(&self.owner).addr() as u64;
        assert!(tree_k::la_tree_release_hold(&mut heap.words,id,&mut self.wire,&mut freed).unwrap());
        for v in freed {if v!=0 {heap.views.remove(&v);}}
    }
}
impl SimpleTree {
    fn prepare_fields(&mut self,k:NodeKey) {
        let n=self.slots[k.index as usize].1.as_ref().unwrap();
        let s=&n.style;
        let t=&n.text_style;
        let data=[s.display as u32,s.writing.mode as u32,s.writing.direction as u32,
            s.overflow[0] as u32,s.overflow[1] as u32,s.flex_grow.to_bits(),s.flex_shrink.to_bits(),
            t.white_space as u32,t.line_break as u32,t.word_break as u32];
        let text=n.text().as_bytes();
        // LaStyleHold has a u32 span. Keep an oversized typed view intact
        // and lend its first page for the nonempty block handle.
        let bytes=if text.len()>u32::MAX as usize {&text[..16384]} else {text};
        let version=n.text.as_ref().map_or(0,|t|t.version.0);
        let mut heap=self.heap.borrow_mut();
        let h=&mut heap.words;
        let need=h.first().copied().unwrap_or(0) as usize+256+bytes.len().div_ceil(8);
        if h.len()<need {h.resize(need,0)}
        assert!(tree_k::la_tree_prepare_fields(&mut self.directory,h,k.index,k.generation,
            &data,bytes,version).unwrap());
    }
    fn capture_fields(&mut self,k:NodeKey)->HeldFields {
        self.prepare_fields(k);
        let mut wire=[0;9];
        assert!(tree_k::la_tree_capture_hold(&self.directory,&mut self.heap.borrow_mut().words,
            k.index,k.generation,&mut wire).unwrap());
        HeldFields{owner:self.heap.clone(),turn:self.turn,wire}
    }
    fn exchange_fields(&mut self,k:NodeKey,mut held:HeldFields){
        self.prepare_fields(k);
        let mut heap=self.heap.borrow_mut();
        let mut views=[0;3];
        // Revalidation may have advanced the tree between journal entries.
        // Lend the original transaction epoch alongside the independent K
        // ticket. The public counter remains monotone during rollback.
        let current=core::mem::replace(&mut self.directory[0],held.turn.0);
        let exchanged=tree_k::la_tree_exchange_hold(&mut self.directory,&heap.words,k.index,k.generation,
            &mut held.wire,&mut views).unwrap();
        self.directory[0]=current;
        assert!(exchanged);
        let n=self.slots[k.index as usize].1.as_mut().unwrap();
        for v in views {
            match v {
                0=>(),
                u32::MAX=>n.text=None,
                _=>match heap.views.remove(&v).unwrap() {
                    TreeView::Box(x)=>n.style=x,
                    TreeView::Style(x)=>n.text_style=x,
                    TreeView::Text(x)=>n.text=Some(x),
                }
            }
        }
    }
    fn unlink_field(&mut self,k:NodeKey,field:u32)->u32 {
        let result=tree_k::la_tree_unlink_field(&mut self.directory,&mut self.heap.borrow_mut().words,
            k.index,k.generation,field).unwrap();
        assert_eq!(result>>32,1);
        result as u32
    }
    fn write_box_view(&mut self,k:NodeKey,value:alloc::rc::Rc<BoxStyle>){
        let id=self.unlink_field(k,0);
        let old=core::mem::replace(&mut self.node_mut(k).style,value);
        if id!=0 {self.heap.borrow_mut().views.insert(id,TreeView::Box(old));}
    }
    fn write_style_view(&mut self,k:NodeKey,value:alloc::rc::Rc<TextStyle>){
        let id=self.unlink_field(k,1);
        let old=core::mem::replace(&mut self.node_mut(k).text_style,value);
        if id!=0 {self.heap.borrow_mut().views.insert(id,TreeView::Style(old));}
    }
    fn write_text_view(&mut self,k:NodeKey,value:Option<alloc::rc::Rc<StoredText>>){
        let id=self.unlink_field(k,2);
        let old=core::mem::replace(&mut self.node_mut(k).text,value);
        if id!=0 {self.heap.borrow_mut().views.insert(id,TreeView::Text(old.unwrap()));}
    }
    fn detach_views(&mut self,k:NodeKey){
        for field in 0..3 {
            let id=self.unlink_field(k,field);
            if id==0 {continue}
            // A removed node can itself be another rollback record.
            let n=self.node(k);
            let view=match field {
                0=>TreeView::Box(n.style.clone()),
                1=>TreeView::Style(n.text_style.clone()),
                _=>TreeView::Text(n.text.clone().unwrap()),
            };
            self.heap.borrow_mut().views.insert(id,view);
        }
    }
}
