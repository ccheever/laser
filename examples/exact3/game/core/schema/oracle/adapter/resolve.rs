fn resolve(registration: Registration) -> Result<Schema, SimError> {
    use crate::gc::gc_schema_new;
    if let Some(hook) = &registration.load_hook {
        (hook.check)(&*hook.definition)?;
    }
    let mut wire = WireLists::lists(&registration.lists);
    for id in &registration.content {
        wire.push(10, *id, "");
    }
    let count = registration.capabilities.len();
    let mut table = vec![0; 8 * (wire.names.len() + count)];
    let mut named = Vec::new();
    let mut owners = Vec::new();
    let s = loop {
        let s = gc_schema_new(
            registration.hz,
            registration.page_rows as u64,
            &wire.words,
            &wire.text,
            count.try_into().unwrap(),
            &mut table,
        )
        .unwrap();
        let (a, b) = (s.first as usize, s.second as usize);
        match s.code {
            0 => break s,
            1 => return Err(SimError::Shape {what:"a tick rate is at least one tick a second"}),
            2 => return Err(SimError::Shape {what:"a page holds 64 or 512 rows"}),
            3 => return Err(SimError::DuplicateList {name: wire.names[a]}),
            4 => return Err(SimError::DuplicateId {name: wire.names[a], other: wire.names[b]}),
            5 => return Err(SimError::DerivedReadsNothing {name: wire.names[a]}),
            6 => return Err(SimError::DerivedReadsUnknown {name: wire.names[a], id: wire.words[b*4+1]}),
            7 => return Err(SimError::DuplicateCapability {name: named[b], first:a, second:b}),
            8 | 9 => return Err(SimError::Content {id: wire.words[a*4+1],
                why: if s.code == 8 {"is not registered"} else {"is declared twice"}}),
            10 => return Err(SimError::Shape {what:"paged resource declaration invalid; register its list and declare it paged once, without content"}),
            11 => {
                let (list, make, _) = registration.capabilities[a];
                let name = make(EngineKey::of(list)).name();
                named.push(name);
                if let Some(id) = list { owners.push((id, name)); }
                wire.push(if list.is_some() {9} else {8}, list.map_or(0, |id| id.0), name);
            }
            code => panic!("schema transport rejected {code} at {a}"),
        }
    };
    // The pages group owns this replaceable validator, including its seeded double.
    if let Some((_, _, _, check)) = registration.paged.first() {
        check(&registration)?;
    }
    let slot = |row: u32| table[8 * row as usize + 7];
    let order = |lane: usize, n: u32| {
        (0..n as usize)
            .map(|i| slot(table[i * 8 + lane]) as usize)
            .collect::<Vec<_>>()
    };
    let resource_bases = registration
        .lists
        .iter()
        .enumerate()
        .map(|(i, l)| (l.id, slot(table[8 * i])))
        .collect();
    let tracks = (0..s.lists as usize)
        .find(|i| table[8 * i] == s.tracks)
        .map_or(&[][..], |i| {
            std::slice::from_ref(registration.lists[i].deadlines.unwrap())
        });
    // Resolve each slot through K, then recover the static Rust callbacks
    // at its coordinates. No type may borrow another type's reader.
    let mut resources = Vec::with_capacity(s.resources as usize);
    for ordinal in 0..s.resources {
        let binding = crate::gc::gc_schema_resource_slot(&wire.words, ordinal).unwrap();
        let entry = &registration.lists[binding.list as usize].resources[binding.entry as usize];
        if entry.id != binding.kind {
            return Err(SimError::Shape { what: "resource binding kind mismatch" });
        }
        resources.push(entry);
    }
    Ok(Schema {
        columns: registration.lists.iter().flat_map(|l| l.columns).collect(),
        resources,
        saved: order(3, s.saved),
        resources_by_id: order(4, s.resources),
        capabilities_by_name: order(5, s.capabilities),
        content: order(6, s.content),
        tracks,
        owners,
        resource_bases,
        registration,
        wire,
    })
}
