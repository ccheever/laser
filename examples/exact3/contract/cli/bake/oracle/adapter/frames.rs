        self.expand_frames(region_id, frames, tuple, &subject, false, out);
    }

    fn expand_frames(&mut self,region_id:RegionsId,frames:&mut Vec<BakeFrame>,tuple:u32,subject:&Value,list:bool,out:&mut Vec<ViewId>){
        let r=self.plan.region(region_id);
        let s=crate::frame_loan::pack(r.kind,r.arms.start,r.arms.len,subject,list);
        let mut d=[0;12];
        let n=cli_k::cli_tree_frames(&s,&mut d).unwrap();
        if n==0 {return;}
        assert_eq!(n,12);
        let word=|i:usize|u32::from_le_bytes(d[i..i+4].try_into().unwrap());
        let arm=ArmsId(word(0));
        for index in 0..word(8) as usize {
            let frame=match (word(4),subject){
                (0,_)=>BakeFrame::When {region:region_id.0,slots:HashMap::new()},
                (1,Value::Option(Some(v)))=>BakeFrame::Bound {region:region_id.0,value:(**v).clone(),slots:HashMap::new()},
                (2,Value::List(items))=>BakeFrame::Row {region:region_id.0,item:items[index].clone(),index,slots:HashMap::new()},
                _=>panic!("invalid K frame"),
            };
            frames.push(frame);
            self.init_arm_slots(arm,frames);
            out.extend(self.collect_children(None,Some(arm),frames,tuple));
            frames.pop();
        }
    }

