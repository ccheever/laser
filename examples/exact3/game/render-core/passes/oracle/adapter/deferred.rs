    let plan = &plans[p as usize];
    let batch = &plan.batches[b as usize];
    let (first, count, base) = batch.range;
    Deferred {
        producer: plan.producer.try_into().unwrap(),
        pipeline: batch.pipeline,
        geometry: batch.geometry,
        first,
        count,
        base,
        scope: batch.scope.map_or(0, |id| 1u64 << 32 | u64::from(id.0)),
        begin: batch.spans.first().map_or(0, |s| s.0),
        end: batch.spans.last().map_or(0, |s| s.1),
        revision: r.slots[plan.producer].store.revision,
    }
