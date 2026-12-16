    fn finish_pipelines(&mut self, pending: &mut PipelineBatch, staged: &mut StagedResources) -> Result<(), Refusal> {
        let archive = self.archive.as_ref();
        let kind = match archive {
            None => 0,
            Some(archive::Archive::Collect(_)) => 1,
            Some(archive::Archive::Loaded(..)) => 2,
        };
        let mut jobs = Vec::with_capacity(pending.len());
        let mut ready = Vec::with_capacity(pending.len());
        for (command_index, id, prepared) in pending.iter() {
            jobs.push(gm_resource_tables::GmPipelineWork {
                command_index: *command_index, id: *id, prepared: 0, error: prepared.is_err() as u32,
            });
            ready.push(gm_resource_tables::GmPrepared {
                depth: prepared.as_ref().is_ok_and(|p| p.depth.is_some()) as u64, ..Default::default()
            });
        }
        let count = gm_resource_tables::gm_resources_work(&mut jobs, kind, &mut ready).unwrap();
        assert!(count as usize <= jobs.len());
        let mut state = [0; 6];
        let mut op = gm_resources::gm_resources_batch(&mut state,0,0,true,kind==2,count as u64).unwrap();
        let mut waiting = std::collections::VecDeque::new();
        let mut items = pending.drain(..);
        let mut error = None;
        while op != 5 {
            let (job, prepared, result) = if op == 1 {
                let job = jobs[state[2] as usize];
                let (_, _, prepared) = items.next().unwrap();
                op = gm_resources::gm_resources_batch(&mut state,1,job.command_index,job.error==0,false,0).unwrap();
                let prepared = match prepared {
                    Err(reason) => { error = Some(reason); continue; }
                    Ok(p) => p,
                };
                self.count.pipelines_created(1);
                if op == 3 {
                    let mut signal = gm_callbacks::GmSignal::default();
                    assert!(gm_callbacks::gm_signal_open(&mut signal,4,job.id as u64,job.command_index as u64+1).unwrap());
                    let rx = ffi::start_pipeline(&self.raw, &prepared.descriptor);
                    waiting.push_back((job, prepared, signal, rx));
                    op = gm_resources::gm_resources_batch(&mut state,3,0,true,false,0).unwrap();
                    continue;
                }
                let result = archive::pipeline(archive, &self.raw, &prepared.descriptor)
                    .map_err(|e| ffi::error_text(Some(&e)));
                (job, prepared, result)
            } else {
                let (job, prepared, mut signal, rx) = waiting.pop_front().unwrap();
                let result = rx.recv().unwrap_or_else(|_|Err("Metal pipeline completion abandoned".into()));
                let delivery = gm_callbacks::gm_signal_finish(&mut signal,job.command_index as u64+1,result.is_ok(),true,0,0).unwrap();
                let result = match delivery {
                    6 => Ok(result.unwrap()),
                    3 => Err(result.err().unwrap()),
                    _ => unreachable!("synchronous pipeline receiver"),
                };
                (job, prepared, result)
            };
            op = gm_resources::gm_resources_batch(&mut state,2,job.command_index,result.is_ok(),false,0).unwrap();
            match result {
                Ok(raw) => staged.insert_pipeline(ready[job.prepared as usize], prepared, raw),
                Err(reason) if state[5] != 0 => error = Some(reason),
                Err(_) => ()
            }
        }
        match error {
            Some(reason) => Err(Refusal { command_index: (state[4]-1) as u32, reason }),
            None => Ok(())
        }
    }
}
