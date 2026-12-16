    use crate::frame_contract as c;
    let mut rows = Vec::new();
    for plan in plans {
        let start = rows.len();
        rows.extend(plan.batches.iter().map(|batch| c::RcCheckedBatch {
            count: batch.range.1,
            span_count: batch.spans.len().try_into().unwrap(),
            ..Default::default()
        }));
        let range = c::RcPlan {
            producer: plan.producer.try_into().unwrap(),
            batches: start.try_into().unwrap(),
            count: plan.batches.len().try_into().unwrap(),
        };
        if c::rc_frame_plan_draws(range, &rows).unwrap() {
            return true;
        }
    }
    false
}
