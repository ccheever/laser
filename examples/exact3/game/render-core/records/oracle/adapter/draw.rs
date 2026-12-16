fn names<'a>(strings: impl Iterator<Item = &'a str>) -> Vec<u8> {
    let mut data = Vec::new();
    for name in strings {
        data.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
        data.extend_from_slice(name.as_bytes());
    }
    data
}

pub(crate) fn draw(pass: &mut Pass<'_>, mut batch: Batch) {
    let (original, vertices) = batch.counted.take().expect("a counted batch");
    if k::rc_count_range(batch.range.is_some(), batch.base_vertex).unwrap() == 601 {
        crate::refusal::counted_range();
    }
    let selected = pass.filter.map_or(Some(original.0), |filter| {
        filter(pass.registered, original.0, pass.pass)
    });
    let pipelines = &pass.registered.pipelines;
    let used = pipelines.len().try_into().unwrap();
    let choice = k::rc_count_choose(
        pass.registered.header,
        used,
        original.0,
        selected.unwrap_or_default(),
        selected.is_some(),
    )
    .unwrap();
    let pipeline = u32::try_from(choice.index).unwrap_or_else(|_| {
        crate::refusal::batch_unregistered(pass.registered.name, pass.pass.name)
    });
    let p = &pipelines[pipeline as usize];
    let descriptor = k::RcPipeline {
        role: p.role as u32,
        layout: u32::from(!p.layout.is_empty()),
        procedural: p.procedural.into(),
        back_to_front: p.back_to_front.into(),
        ..Default::default()
    };
    let status = k::rc_count_admit(
        pass.registered.header,
        used,
        &choice,
        &descriptor,
        vertices,
        pass.pass.role as u32,
        pass.store.seeded(crate::RenderFault::ValidateDeclinedCount),
        pass.validate_reads,
        &names(p.samples.iter().map(|s| s.1)),
        &names(pass.pass.reads.iter().copied()),
    )
    .unwrap();
    match status as u32 {
        0 => (),
        1 => crate::refusal::counted_layout(),
        2 => crate::refusal::counted_vertices(),
        3 => crate::refusal::batch_unregistered(pass.registered.name, pass.pass.name),
        244 => crate::refusal::batch_role(
            pass.registered.name,
            pass.pass.name,
            crate::refusal::role_name(p.role),
            crate::refusal::role_name(pass.pass.role),
        ),
        247 => crate::refusal::batch_sample(
            pass.registered.name,
            pass.pass.name,
            p.samples[(status >> 32) as usize].1,
        ),
        _ => unreachable!(),
    }
    let counts = Counts::new(pass.store.counts(pass.scope, &batch.keys));
    #[cfg(all(test, debug_assertions))]
    let counts = Counts {
        scan: pass.store.seeded(crate::RenderFault::CountPlanningScan),
        ..counts
    };
    let mut index = counts.index;
    let mut plain = Vec::new();
    Pass {
        collected: Some(&mut plain),
        draws: &mut 0,
        ..*pass
    }
    .ordinary(batch);
    for normal in plain {
        let row = k::RcCheckedBatch {
            pipeline: normal.pipeline,
            geometry: normal.geometry,
            indexed: normal.indexed.into(),
            first: normal.range.0,
            count: normal.range.1,
            base_vertex: normal.range.2,
            deferred: pipelines[normal.pipeline as usize].back_to_front.into(),
            ..Default::default()
        };
        let spec = k::RcCountSpec {
            pipeline,
            vertices,
            accepted: choice.accepted,
            deferred: descriptor.back_to_front,
            scan: counts.scan.into(),
        };
        let mut requests = [k::RcCountRequest::default(); 32];
        for &(mut at, end) in &normal.spans {
            loop {
                let page = k::rc_count_page(
                    &mut index,
                    &counts.nodes,
                    &row,
                    spec,
                    at,
                    end,
                    &mut requests,
                )
                .unwrap();
                #[cfg(debug_assertions)]
                pass.store
                    .planning_steps
                    .set(pass.store.planning_steps.get() + page.steps);
                *pass.draws += u64::from(page.used);
                if let Some(out) = &mut pass.collected {
                    for r in &requests[..page.used as usize] {
                        let b = r.batch;
                        out.push(CheckedBatch {
                            pipeline: b.pipeline,
                            geometry: b.geometry,
                            indexed: b.indexed != 0,
                            deferred: b.deferred != 0,
                            range: (b.first, b.count, b.base_vertex),
                            spans: vec![(r.start, r.end)],
                            clips: Vec::new(),
                            scope: normal.scope,
                        });
                    }
                }
                match page.status {
                    0 => break,
                    1 => crate::refusal::counted_vertices(),
                    2 => at = page.next,
                    _ => unreachable!(),
                }
            }
        }
    }
    #[cfg(debug_assertions)]
    pass.store
        .planning_steps
        .set(pass.store.planning_steps.get() + index.comparisons);
}
