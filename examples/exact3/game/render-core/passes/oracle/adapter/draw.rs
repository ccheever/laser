        let producer = self.registered.owner;
        let mut plan = k::RcPlan { producer, batches: 0, count: 0 };
        let mut rows = [k::RcCheckedBatch::default()];
        let value = k::RcCheckedBatch {
            pipeline: batch.pipeline.0,
            geometry: batch.geometry.0,
            indexed: indexed as u8,
            first,
            count,
            base_vertex: batch.base_vertex,
            spans: 0,
            span_count: spans.len().try_into().unwrap(),
            clips: 0,
            clip_count: clips.len().try_into().unwrap(),
            scope: self.scope.map_or(0, |view|view.0),
            deferred: pipeline.back_to_front as u8,
        };
        assert!(k::rc_pass_draw(&mut plan, &mut rows, producer, &value, value.span_count, value.clip_count).unwrap());
        let [row] = rows;
        *self.draws += u64::from(row.span_count);
        if let Some(collected) = &mut self.collected {
            collected.push(CheckedBatch {
                pipeline: row.pipeline,
                geometry: row.geometry,
                indexed: row.indexed != 0,
                range: (row.first, row.count, row.base_vertex),
                spans,
                clips,
                scope: self.scope,
                deferred: row.deferred != 0,
            });
        }
