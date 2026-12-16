    fn finish_pipelines(&mut self, pending: &mut PipelineBatch, staged: &mut StagedResources) -> Result<(), Refusal> {
        let archive = self.archive.as_ref();
        let kind = match archive {
            None => 0,
            Some(archive::Archive::Collect(_)) => 1,
            Some(archive::Archive::Loaded(..)) => 2,
        };
        let n = pending.batch.count as usize;
        let mut state = [0; 6];
        let mut op = gm_resource_registry::gm_resources_begin(
            &mut pending.batch, &mut pending.jobs[..n], &mut pending.ready[..n], kind, &mut state,
        ).unwrap();
        let mut waiting = [const { None }; 8];
        let mut error = None;
        while op != 5 {
            let (job, prepared, result) = if op == 1 {
                let job = pending.jobs[state[2] as usize];
                let prepared = pending.loans[job.prepared as usize].take().unwrap();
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
                    waiting[job.prepared as usize] = Some((prepared, signal, rx));
                    op = gm_resources::gm_resources_batch(&mut state,3,0,true,false,0).unwrap();
                    continue;
                }
                let result = archive::pipeline(archive, &self.raw, &prepared.descriptor)
                    .map_err(|e| ffi::error_text(Some(&e)));
                (job, prepared, result)
            } else {
                let job = pending.jobs[state[3] as usize];
                let (prepared, mut signal, rx) = waiting[job.prepared as usize].take().unwrap();
                let result = rx.recv().unwrap_or_else(|_|Err(resource_failure(5)));
                let delivery = gm_callbacks::gm_signal_finish(&mut signal,job.command_index as u64+1,result.is_ok(),true,0,0).unwrap();
                let result = match delivery {
                    6 => Ok(result.unwrap()),
                    3 => Err(result.err().unwrap()),
                    _ => unreachable!("synchronous pipeline receiver"),
                };
                (job, prepared, result)
            };
            let mut metadata = gm_resource_registry::GmPipeline::default();
            let mut entry = gm_resource_registry::GmArchiveEntry::default();
            op = gm_resource_registry::gm_resources_reply(
                &mut state, job.command_index, result.is_ok(), &pending.ready[job.prepared as usize],
                &mut metadata, &mut entry,
            ).unwrap();
            assert_ne!(op, 0);
            match result {
                Ok(raw) => staged.insert_pipeline(metadata, entry, prepared, raw),
                Err(reason) if state[5] != 0 => error = Some(reason),
                Err(_) => ()
            }
        }
        match error {
            Some(reason) => Err(Refusal { command_index: u32::try_from(state[4]-1).unwrap(), reason }),
            None => Ok(())
        }
    }
}
