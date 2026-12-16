        let count=tree_count(self.node(k).children.len());
        let mut ticket=RemovedLoan(vec![0;68+5*count as usize],self.heap.clone());
        assert!(tree_k::la_tree_can_recycle(k.generation.into()).unwrap(),"node generation exhausted");
        self.prepare_fields(k);
        let n=self.slots[k.index as usize].1.as_ref().unwrap();
        let row=&mut self.directory[24+k.index as usize*56..];
        row[22..27].copy_from_slice(&[n.ordinal.at.into(),n.ordinal.length.into(),n.ordinal.offset.into(),
            n.keyword_children.items.into(),n.keyword_children.unread.into()]);
        tree_proof(&mut row[30..41],n.deps,n.hints);
        let mut image=slot_image(&self.directory,k.index);
        assert!(tree_k::la_tree_remove_save(&mut image,&mut ticket.0,k.index,k.generation,
            parent.map_or(0,|p|p.index+1),index.map_or(u32::MAX,tree_count),
            parent_epoch.map_or(0,|p|p.0),count,member).unwrap());
        return_slot(&mut self.directory,k.index,&image);
        let slot=&mut self.slots[k.index as usize];
        let TreeNode{children,style,text_style,text,refusing_children,anonymous,..}=*slot.1.take().unwrap();
        let views=RemovedViews{children,style,text_style,text,refusing_children,anonymous};
        slot.0=self.directory[24+k.index as usize*56] as u32;
        if let Some(removed)=&mut self.removed {removed.push(k);}
        self.bump_natural_gen();
        RemovedNode {
            key:k, parent,
            index:(ticket.0[4]!=u32::MAX as u64).then_some(ticket.0[4] as usize),
            views,ticket,
        }
    }

    fn move_removed_child(&mut self,ticket:&mut RemovedLoan,c:NodeKey,parent:NodeKey,restore:bool){
        let n=self.node_mut(c);
        let mut view=[(u64::from(c.generation)<<32)|u64::from(c.index),
            n.parent.map_or(0,|p|u64::from(p.index)+1),n.epoch.0,
            n.ordinal.at.into(),n.ordinal.length.into(),n.ordinal.offset.into()];
        let mut image=slot_image(&self.directory,c.index);
        assert!(tree_k::la_tree_remove_child(&mut image,&mut ticket.0,&mut view,restore).unwrap());
        return_slot(&mut self.directory,c.index,&image);
        let n=self.node_mut(c);
        n.parent=(view[1]!=0).then_some(parent);
        n.epoch=Epoch(view[2]);
        n.ordinal=order::Ordinal{at:view[3] as u32,length:view[4] as u8,offset:view[5] as u8};
    }

    pub(crate) fn orphan_children<'a>(&mut self, removed:&'a mut RemovedNode)->&'a [NodeKey] {
        let start=removed.ticket.0[7] as u32;
        let end=tree_k::la_tree_orphan_end(start,removed.ticket.0[6] as u32).unwrap();
        let children=&removed.views.children[start as usize..end as usize];
        for &c in children {self.move_removed_child(&mut removed.ticket,c,removed.key,false);}
        assert_eq!(removed.ticket.0[7],u64::from(end));
        children
    }

    pub(crate) fn restore_children(&mut self,removed:&mut RemovedNode)->bool {
        let end=removed.ticket.0[7] as u32;
        let start=tree_k::la_tree_rewind_start(end).unwrap();
        assert!(end-start<=64);
        for &c in removed.views.children[start as usize..end as usize].iter().rev(){
            self.move_removed_child(&mut removed.ticket,c,removed.key,true);
        }
        removed.ticket.0[7]!=0
    }

    pub(crate) fn restore_removed(&mut self,mut removed:RemovedNode,walk:&mut AncestorUndo) {
        self.journal_leaves();
        let k=removed.key;
        let epoch=Epoch(removed.ticket.0[5]);
        if let Some(p)=removed.parent {self.node_mut(p).children.reserve(1);}
        let tree=self.directory[4];
        let mut image=slot_image(&self.directory,k.index);
        assert!(tree_k::la_tree_remove_finish(&mut image,&mut removed.ticket.0,
            &mut self.heap.borrow_mut().words,tree,true).unwrap());
        return_slot(&mut self.directory,k.index,&image);
        let row=&self.directory[24+56*k.index as usize..];
        let member=row[12]!=0;
        let RemovedViews{children,style,text_style,text,refusing_children,anonymous}=removed.views;
        let node=TreeNode{
            parent:removed.parent,children,style,text_style,text,refusing_children,anonymous,
            ordinal:order::Ordinal{at:row[22] as u32,length:row[23] as u8,offset:row[24] as u8},
            paragraph_limit:core::num::NonZeroU32::new(row[11] as u32),
            epoch:Epoch(row[3]),style_epoch:Epoch(row[4]),has_leaf:member,
            unsupported_boxes:row[16] as u32,
            refusal:(row[15]!=0).then(||Box::new(self.heap.borrow().reasons[row[15] as usize-1])),
            keyword_children:KeywordUses{items:row[25] as u32,unread:row[26] as u32},
            deps:SubtreeDeps{percentage:[row[30],row[31]],calc:[row[32],row[33]],available_block:row[34],
                viewport:row[35],clearance:row[36],nan_lengths:row[37]},
            hints:SubtreeHints{unproven_natural_height:row[38],intrinsic_depends_on_block:row[39],node_flags:row[40] as u8},
        };
        self.slots[k.index as usize]=(row[0] as u32,Some(Box::new(node)));
        if let Some(table)=&mut self.leaves {table.restore(k,member);}
        if let (Some(p),Some(i))=(removed.parent,removed.index) {
            self.undo_attach(k,(p,i),walk);
            self.node_mut(p).epoch=epoch;
        }
        self.bump_natural_gen();
    }
}

pub(crate) struct NodeFieldsSnapshot {held:HeldFields}

// These views back Rust references. The scalar row and all child
// rewind entries belong to the K removal ticket.
struct RemovedViews {
    children:Vec<NodeKey>,
    style:alloc::rc::Rc<BoxStyle>,
    text_style:alloc::rc::Rc<TextStyle>,
    text:Option<alloc::rc::Rc<StoredText>>,
    refusing_children:RefusingChildren,
    anonymous:core::cell::OnceCell<Box<BoxStyle>>,
}
struct RemovedLoan(Vec<u64>,TreeHeapOwner);
impl Drop for RemovedLoan {
    fn drop(&mut self){
        let h=&mut self.0;
        // A dropped job can abandon a partially orphaned loan. Only a
        // completed removal commits. A restored ticket is already empty.
        if h[3]!=0 && h[6]==h[7] {
            let identity=alloc::rc::Rc::as_ptr(&self.1).addr() as u64;
            assert!(tree_k::la_tree_remove_finish(&mut [],h,&mut self.1.borrow_mut().words,identity,false).unwrap());
        }
    }
}

impl RemovedNode {
    pub(crate) fn orphaned(&self)->bool {self.ticket.0[7]==self.ticket.0[6]}
}

pub(crate) struct RemovedNode {
    pub(crate) key:NodeKey,
    pub(crate) parent:Option<NodeKey>,
    pub(crate) index:Option<usize>,
    views:RemovedViews,
    ticket:RemovedLoan,
}
