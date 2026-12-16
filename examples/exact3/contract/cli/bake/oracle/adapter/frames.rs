        self.expand_frames(region_id, frames, tuple, &subject, false, out);
    }

    fn expand_frames(&mut self,region_id:RegionsId,frames:&mut LiveFrames,tuple:u32,subject:&Value,list:bool,out:&mut Vec<ViewId>){
        let r=self.plan.region(region_id);
        let s=crate::frame_loan::pack(r.kind,r.arms.start,r.arms.len,subject,list);
        let mut d=[0;12];
        let n=cli_k::cli_tree_frames(&s,&mut d).unwrap();
        if n==0 {return;}
        assert_eq!(n,12);
        let word=|i:usize|u32::from_le_bytes(d[i..i+4].try_into().unwrap());
        let arm=ArmsId(word(0));
        for index in 0..word(8) as usize {
            match (word(4),subject){
                (0,_)=>frames.add([0,region_id.0,0,0,0]),
                (1,Value::Option(Some(v)))=>frames.enter(2,region_id.0,(**v).clone(),0),
                (2,Value::List(items))=>frames.enter(1,region_id.0,items[index].clone(),index as u32),
                _=>panic!("invalid K frame"),
            }
            self.init_arm_slots(arm,frames);
            out.extend(self.collect_children(None,Some(arm),frames,tuple));
            frames.pop();
        }
    }
