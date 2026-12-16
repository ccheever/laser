    pub(super) fn new(plan: &'a Plan, eval: &'a BakeEval) -> Self {
        let input = crate::tree_loan::pack(plan);
        let mut index = vec![0;20 + input.len()*2];
        let n=cli_k::cli_tree_builder_new(&input,&mut index[20..]).expect("K tree trap");
        index.truncate(20+usize::try_from(n).expect("K tree loan"));
        let items=plan.nodes.len()+plan.regions.len()+plan.component_uses.len()+plan.component_slots.len();
        index[12..16].copy_from_slice(&u32::try_from(plan.nodes.len()).unwrap().to_le_bytes());
        index[16..20].copy_from_slice(&u32::try_from(items).unwrap().to_le_bytes());
        Self { plan,eval,index,ops:crate::batch_loan::Batch::default(),projection:super::Projection::new(),journal:vec![] }
    }

    fn members(&mut self, op:u32, parent:Option<NodesId>,arm:Option<ArmsId>)->Vec<u8>{
        for (word,v) in self.index[..12].chunks_exact_mut(4).zip([op,parent.map_or(!0,|x|x.0),arm.map_or(!0,|x|x.0)]) {
            word.copy_from_slice(&v.to_le_bytes());
        }
        let mut dst=vec![0;64];
        loop {
            let n=cli_k::cli_tree_members_entry(&self.index,&mut dst).unwrap();
            if n== -1 {dst.resize(cli_k::grow(dst.len()),0);continue;}
            dst.truncate(usize::try_from(n).expect("invalid K tree index"));
            return dst;
        }
    }

    fn child(row:&[u8])->ChildItem{
        let id=u32::from_le_bytes(row[4..8].try_into().unwrap());
        match u32::from_le_bytes(row[..4].try_into().unwrap()){
            0=>ChildItem::Node(NodesId(id)),
            1=>ChildItem::Region(RegionsId(id)),
            2=>ChildItem::Use(ComponentUsesId(id)),
            3=>ChildItem::Slot(id),
            _=>panic!("invalid K child item"),
        }
    }
