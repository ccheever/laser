                let mut pipelines = Vec::new();
                for batch in &plan.batches {
                    let p = batch.pipeline;
                    let pipeline = &slot.registered.pipelines[p as usize];
                    let row = crate::frame_contract::RcPipeline {
                        role: u32::from(pipeline.role == Role::DepthOnly),
                        linear: pipeline.linear.into(),
                        sample_count: pipeline.samples.len().try_into().unwrap(),
                        ..Default::default()
                    };
                    let request = crate::frame_contract::rc_frame_prepare(&row, FIXED,
                        alternate.is_some(), !batch.spans.is_empty()).unwrap();
                    match request & 3 {
                        1 => self.gpu.ensure_pipeline(&mut w, i, p, slot),
                        2 => self.gpu.prepare_variant::<MULTI>(&mut w, i, p, slot, selection),
                        _ => (),
                    }
                    if request & 4 != 0 { pipelines.push(p); }
                }
                let count = crate::frame_contract::rc_frame_inputs(&mut pipelines).unwrap();
                for &p in &pipelines[..count as usize] {
                    self.gpu.inputs::<MULTI>(&mut w, id.0, i, p, slot);
                }
