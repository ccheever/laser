        let count=tree_count(self.node(k).children.len());
        let mut ticket=RemovedLoan(vec![0;68+5*count as usize]);
        assert!(tree_k::la_tree_can_recycle(k.generation.into()).unwrap(),"node generation exhausted");
        self.detach_views(k);
        assert!(tree_k::la_tree_remove_save(&mut self.directory,&mut ticket.0,k.index,k.generation,
            parent.map_or(0,|p|p.index+1),index.map_or(u32::MAX,tree_count),
            parent_epoch.map_or(0,|p|p.0),count,member).unwrap());
        let slot=&mut self.slots[k.index as usize];
        let mut node=slot.1.take().unwrap();
        slot.0=self.directory[24+k.index as usize*56] as u32;
        node.parent=parent;
        if let Some(removed)=&mut self.removed {removed.push(k);}
        self.bump_natural_gen();
        RemovedNode {
            key:k, parent,
            index:(ticket.0[4]!=u32::MAX as u64).then_some(ticket.0[4] as usize),
            node,ticket,
        }
    }

    fn move_removed_child(&mut self,ticket:&mut RemovedLoan,c:NodeKey,parent:NodeKey,restore:bool){
        let n=self.node_mut(c);
        let mut view=[(u64::from(c.generation)<<32)|u64::from(c.index),
            n.parent.map_or(0,|p|u64::from(p.index)+1),n.epoch.0,
            n.ordinal.at.into(),n.ordinal.length.into(),n.ordinal.offset.into()];
        assert!(tree_k::la_tree_remove_child(&mut self.directory,&mut ticket.0,&mut view,restore).unwrap());
        let n=self.node_mut(c);
        n.parent=(view[1]!=0).then_some(parent);
        n.epoch=Epoch(view[2]);
        n.ordinal=order::Ordinal{at:view[3] as u32,length:view[4] as u8,offset:view[5] as u8};
    }

    pub(crate) fn orphan_children<'a>(&mut self, removed:&'a mut RemovedNode)->&'a [NodeKey] {
        let start=removed.ticket.0[7] as u32;
        let end=tree_k::la_tree_orphan_end(start,removed.ticket.0[6] as u32).unwrap();
        let children=&removed.node.children[start as usize..end as usize];
        for &c in children {self.move_removed_child(&mut removed.ticket,c,removed.key,false);}
        assert_eq!(removed.ticket.0[7],u64::from(end));
        children
    }

    pub(crate) fn restore_children(&mut self,removed:&mut RemovedNode)->bool {
        let end=removed.ticket.0[7] as u32;
        let start=tree_k::la_tree_rewind_start(end).unwrap();
        assert!(end-start<=64);
        for &c in removed.node.children[start as usize..end as usize].iter().rev(){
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
        assert!(tree_k::la_tree_remove_finish(&mut self.directory,&mut removed.ticket.0,tree,true).unwrap());
        let row=&self.directory[24+56*k.index as usize..];
        let member=row[12]!=0;
        removed.node.has_leaf=member;
        self.slots[k.index as usize]=(row[0] as u32,Some(removed.node));
        if let Some(table)=&mut self.leaves {table.restore(k,member);}
        if let (Some(p),Some(i))=(removed.parent,removed.index) {
            self.undo_attach(k,(p,i),walk);
            self.node_mut(p).epoch=epoch;
        }
        self.bump_natural_gen();
    }
}

pub(crate) struct NodeFieldsSnapshot {held:HeldFields}

struct RemovedLoan(Vec<u64>);
impl Drop for RemovedLoan {
    fn drop(&mut self){
        let h=&mut self.0;
        // A dropped job can abandon a partially orphaned loan. Only a
        // completed removal commits. A restored ticket is already empty.
        if h[3]!=0 && h[6]==h[7] {
            let identity=h[0];
            assert!(tree_k::la_tree_remove_finish(&mut [],h,identity,false).unwrap());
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
    node:Box<TreeNode>,
    ticket:RemovedLoan,
}
