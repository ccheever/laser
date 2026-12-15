fn hook_plan(schema: &Schema) -> Vec<u64> {
    schema
        .registration
        .initialisers
        .iter()
        .enumerate()
        .flat_map(|(i, init)| [init.id, 0, init.supplied as u64, 0, 0, i as u64])
        .collect()
}
#[cfg(debug_assertions)]
fn charge(work: &Work, stage: u32, bytes: usize) {
    work.count(|w| {
        let mut v = k::GcContentWork {
            setups: w.setups,
            makers: w.makers,
            resolutions: w.resolutions,
            decoded: w.decoded,
            hashed: w.hashed,
            encoded: w.encoded,
        };
        assert!(k::gc_content_charge(&mut v, stage, bytes as u64).unwrap());
        *w = ContentWork {
            setups: v.setups,
            makers: v.makers,
            resolutions: v.resolutions,
            decoded: v.decoded,
            hashed: v.hashed,
            encoded: v.encoded,
        };
    });
}
fn initialise(
    schema: &Schema,
    args: &dyn Any,
    source: Option<&Content>,
    starts: &[(u64, u64)],
    pending: &crate::input::Pending,
) -> Result<Initialised, Fragment> {
    let ops = schema.registration.supplied_ops;
    let plan = hook_plan(schema);
    let ids = starts
        .iter()
        .flat_map(|&(id, d)| [id, d])
        .collect::<Vec<_>>();
    let work = Work::default();
    let mut content = None;
    let mut values = Vec::new();
    let mut state = 0;
    let mut failure = None;
    loop {
        let request =
            k::gc_content_setup_request(&plan, &ids, state, ops.is_some(), failure.is_some())
                .unwrap();
        state = request.next;
        failure = match request.action {
            0 => break,
            1 => (ops.unwrap().check)(schema, source, starts, pending),
            2 => {
                let init = &schema.registration.initialisers[request.hook as usize];
                let digest = starts.get(request.start as usize).map(|p| p.1);
                (init.make)(args, schema, &work, source, digest).map(|v| values.push(v))
            }
            3 => (ops.unwrap().prepare)(source, schema, &work, pending, &values)
                .map(|v| content = Some(v)),
            4 => refuse_pending(schema, pending),
            _ => return Err(failure.unwrap()),
        }
        .err();
    }
    Ok(Box::new(move |sim| {
        for value in values {
            sim.world.resources.set_content(&value, crate::Revision(0));
        }
        sim.world.resources.content_work = work;
        sim.content = content;
    }))
}
