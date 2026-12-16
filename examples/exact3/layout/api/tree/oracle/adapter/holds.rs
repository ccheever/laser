// The job API requires typed, borrowed Rust values. Keep a displaced
// view only when the K heap says another hold still owns it.
enum TreeView {
    Box(alloc::rc::Rc<BoxStyle>),
    Style(alloc::rc::Rc<TextStyle>),
    Text(alloc::rc::Rc<StoredText>),
}
#[derive(Default)]
struct TreeHeap {
    journal:[u64;2],
    depth:u32,
    words:Vec<u64>,
    reasons:Vec<LayoutRefusal>,
    views:alloc::collections::BTreeMap<u32,TreeView>,
}
type TreeHeapOwner=alloc::rc::Rc<core::cell::RefCell<TreeHeap>>;
struct HeldFields {
    meta:[u64;12],ordinal:u64,serial:u64,
    _source:Option<alloc::rc::Rc<dyn crate::MeasureLeaf>>,
    _pages:Option<admission::PageLease>, owner:TreeHeapOwner, wire:[u64;16] }
impl Drop for HeldFields {
    fn drop(&mut self){
        let mut heap=self.owner.borrow_mut();
        let mut freed=[0;3];
        let id=alloc::rc::Rc::as_ptr(&self.owner).addr() as u64;
        if self.meta[10]!=0 {
            assert!(tree_k::la_tree_node_take(id,heap.journal[0],self.ordinal,self.serial,heap.depth,true,
                &mut self.wire,&mut self.meta).unwrap());
        }
        assert!(tree_k::la_tree_release_hold(&mut heap.words,id,&mut self.wire,&mut freed).unwrap());
        for v in freed {if v!=0 {heap.views.remove(&v);}}
    }
}
impl SimpleTree {
    pub(crate) fn new_journal(&mut self){
        let mut heap=self.heap.borrow_mut();
        heap.journal[0]=heap.journal[0].checked_add(1).unwrap();
    }
    fn prepare_fields(&mut self,k:NodeKey) {
        let (header,page)=slot_page(&mut self.directory,k.index);
        assert!(tree_k::la_tree_page_live(header,page,k.index,k.generation).unwrap());
        let n=self.slots[k.index as usize].1.as_ref().unwrap();
        let s=&n.style;
        let t=&n.text_style;
        let mut heap=self.heap.borrow_mut();
        // Nonzero refusal handles map back to immutable Rust enum views.
        let reason=n.refusal.as_deref().map_or(0,|r| {
            let i=heap.reasons.iter().position(|v|v==r).unwrap_or_else(|| {
                heap.reasons.push(*r);
                heap.reasons.len()-1
            });
            tree_count(i+1)
        });
        let member=self.leaves.as_ref().map_or(0,|table|match table.get(k) {
            None=>0,Some(None)=>1,Some(Some(_))=>2,
        });
        let data=[s.display as u32,s.writing.mode as u32,s.writing.direction as u32,
            s.overflow[0] as u32,s.overflow[1] as u32,s.flex_grow.to_bits(),s.flex_shrink.to_bits(),
            t.white_space as u32,t.line_break as u32,t.word_break as u32,
            n.paragraph_limit.map_or(0,|p|p.get()),reason,member,n.unsupported_boxes];
        let text=n.text().as_bytes();
        // The small style block supplies only a view ID. The page
        // ticket owns the complete length, class and byte allocation.
        let bytes=&text[..text.len().min(16384)];
        let version=n.text.as_ref().map_or(0,|t|t.version.0);
        let h=&mut heap.words;
        let need=h.first().copied().unwrap_or(0) as usize+256+bytes.len().div_ceil(8);
        if h.len()<need {h.resize(need,0)}
        let mut image=slot_image(&self.directory,k.index);
        image[1]=1;
        image[2]=0;
        assert!(tree_k::la_tree_prepare_fields(&mut image,h,0,k.generation,
            &data,bytes,version,n.epoch.0,n.style_epoch.0).unwrap());
        slot_page(&mut self.directory,k.index).1.copy_from_slice(&image[24..]);
    }
    fn capture_fields(&mut self,k:NodeKey,ordinal:u64)->HeldFields {
        self.prepare_fields(k);
        let mut wire=[0;16];
        let mut meta=[0;12];
        let mut image=slot_image(&self.directory,k.index);
        image[1]=1;
        image[2]=0;
        let mut heap=self.heap.borrow_mut();
        let heap=&mut *heap;
        assert!(tree_k::la_tree_node_push(&image,&mut heap.words,&mut heap.journal,ordinal,
            k.index,k.generation,heap.depth,&mut wire,&mut meta).unwrap());
        let pages=self.node(k).text.as_ref().map(|t|t.pages.clone());
        let source=self.leaves.as_ref().and_then(|v|v.get(k)).flatten().cloned();
        HeldFields{_pages:pages,_source:source,owner:self.heap.clone(),wire,meta,ordinal,serial:heap.journal[1]}
    }
    fn exchange_fields(&mut self,k:NodeKey,held:&mut HeldFields){
        self.prepare_fields(k);
        let mut heap=self.heap.borrow_mut();
        let mut views=[0;3];
        let mut image=slot_image(&self.directory,k.index);
        image[1]=1;
        image[2]=0;
        assert_eq!(held.wire[2],(u64::from(k.generation)<<32)|u64::from(k.index));
        assert!(tree_k::la_tree_node_take(image[4],heap.journal[0],held.ordinal,held.serial,heap.depth,false,
            &mut held.wire,&mut held.meta).unwrap());
        assert!(tree_k::la_tree_restore_ticket(&mut image,&heap.words,0,k.generation,
            &mut held.wire,&mut views).unwrap());
        slot_page(&mut self.directory,k.index).1.copy_from_slice(&image[24..]);
        let n=self.slots[k.index as usize].1.as_mut().unwrap();
        let row=&self.directory[24+56*k.index as usize..];
        n.epoch=Epoch(row[3]);
        n.style_epoch=Epoch(row[4]);
        n.paragraph_limit=core::num::NonZeroU32::new(row[11] as u32);
        n.has_leaf=row[12]!=0;
        n.refusal=(row[15]!=0).then(||Box::new(heap.reasons[row[15] as usize-1]));
        n.unsupported_boxes=row[16] as u32;
        n.anonymous=core::cell::OnceCell::new();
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
        let mut image=slot_image(&self.directory,k.index);
        image[1]=1;
        image[2]=0;
        let result=tree_k::la_tree_unlink_field(&mut image,&mut self.heap.borrow_mut().words,
            0,k.generation,field).unwrap();
        slot_page(&mut self.directory,k.index).1.copy_from_slice(&image[24..]);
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
