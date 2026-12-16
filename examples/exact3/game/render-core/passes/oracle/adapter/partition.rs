        #[cfg(debug_assertions)]
        let room = self.deferred.capacity();
        self.deferred.clear();
        for (p, plan) in plans.iter().enumerate() {
            let header = r.slots[plan.producer].registered.header;
            let mut emit = r.gpu.emit(w, view, plan.producer, now, samples);
            let mut rows = [k::RcCheckedBatch::default(); 32];
            let mut ids = [0; 32];
            for (window, chunk) in plan.batches.chunks(32).enumerate() {
                for (row, b) in rows.iter_mut().zip(chunk) {
                    *row = k::RcCheckedBatch {
                        pipeline: b.pipeline, geometry: b.geometry, indexed: b.indexed as u8,
                        first: b.range.0, count: b.range.1, base_vertex: b.range.2,
                        spans: 0, span_count: b.spans.len().try_into().unwrap(),
                        clips: 0, clip_count: b.clips.len().try_into().unwrap(),
                        scope: b.scope.map_or(0, |id|id.0), deferred: b.deferred as u8,
                    };
                }
                let n = k::rc_phase_partition(header, r.identity, plan.producer.try_into().unwrap(),
                    &rows[..chunk.len()], &mut ids).unwrap() as usize;
                let (now, later) = ids[..chunk.len()].split_at(n);
                for &i in now {
                    let b = &chunk[i as usize];
                    emit.batch::<false>(b.pipeline, b.geometry, b.indexed, b.range, &b.spans);
                    r.counters.draws += b.draws(false);
                }
                self.deferred.extend(later.iter().map(|&b|
                    (p as u32, (window * 32 + b as usize).try_into().unwrap())));
            }
        }
