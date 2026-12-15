    fn finish_pipelines(&mut self,pending:&mut PipelineBatch,staged:&mut StagedResources)->Result<(),Refusal>{
        let archive=self.archive.as_ref();
        let loaded=matches!(archive,Some(archive::Archive::Loaded(..)));
        let mut state=[0;6];
        let mut op=gm_resources::gm_resources_batch(&mut state,0,0,true,loaded,pending.len() as u64).unwrap();
        let mut waiting=std::collections::VecDeque::new();
        let mut items=pending.drain(..);
        let mut error=None;
        while op!=5{
            let (command_index, id, prepared, result)=if op==1{
                let (command_index,id,prepared)=items.next().unwrap();
                op=gm_resources::gm_resources_batch(&mut state,1,command_index,prepared.is_ok(),false,0).unwrap();
                let prepared=match prepared{
                    Err(reason)=>{error=Some(reason);continue;}
                    Ok(p)=>p,
                };
                self.count.pipelines_created(1);
                if op==3{
                    let rx=ffi::start_pipeline(&self.raw,&prepared.descriptor);
                    waiting.push_back((command_index,id,prepared,rx));
                    op=gm_resources::gm_resources_batch(&mut state,3,0,true,false,0).unwrap();
                    continue;
                }
                let result=archive::pipeline(archive,&self.raw,&prepared.descriptor).map_err(|e|ffi::error_text(Some(&e)));
                (command_index,id,prepared,result)
            }else{
                let (index,id,prepared,rx)=waiting.pop_front().unwrap();
                let result=rx.recv().unwrap_or_else(|_|Err("Metal pipeline completion abandoned".into()));
                (index,id,prepared,result)
            };
            op=gm_resources::gm_resources_batch(&mut state,2,command_index,result.is_ok(),false,0).unwrap();
            match result{
                Ok(raw)=>staged.insert_pipeline(id,prepared,raw),
                Err(reason) if state[5]!=0=>error=Some(reason),
                Err(_)=>()
            }
        }
        match error{
            Some(reason)=>Err(Refusal{command_index:(state[4]-1) as u32,reason}),
            None=>Ok(())
        }
    }
}
