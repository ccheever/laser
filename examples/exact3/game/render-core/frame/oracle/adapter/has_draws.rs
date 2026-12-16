    use crate::frame_contract as c;
    let mut rows = Vec::new();
    for plan in plans {
        let start = rows.len();
        rows.resize(start + plan.batches.len(), c::RcCheckedBatch::default());
        let mut range = c::RcPlan::default();
        for batch in &plan.batches {
            let b = c::RcCheckedBatch {
                pipeline: batch.pipeline, geometry: batch.geometry, indexed: batch.indexed.into(),
                first: batch.range.0, count: batch.range.1, base_vertex: batch.range.2,
                spans: 0, span_count: batch.spans.len().try_into().unwrap(),
                clips: 0, clip_count: batch.clips.len().try_into().unwrap(),
                // Local scope index into [world, batch view]. ViewId(0) is valid.
                scope: u32::from(batch.scope.is_some()), deferred: batch.deferred.into(),
            };
            assert!(c::rc_frame_batch(&mut range, &mut rows, plan.producer.try_into().unwrap(),
                start.try_into().unwrap(), &b, b.span_count, b.clip_count).unwrap());
        }
        if c::rc_frame_plan_draws(range, &rows).unwrap() {
            return true;
        }
    }
    false
}
