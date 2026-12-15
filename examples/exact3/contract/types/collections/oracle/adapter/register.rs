pub(super) fn declare(file: &File, shapes: &Shapes) -> Result<Option<Box<Collections>>, TypeError> {
    let input = register_input::Loan::new(file);
    let (status, plan) = crate::co::plan(k::ct_collections_register, &input.p, &input.pool);
    if status == 0 {
        return Ok(None);
    }
    if let Some((e, _)) = collection_count_error(file.collections().iter()) {
        return Err(e);
    }
    for d in file.collections() {
        check_row(d, shapes)?;
    }
    let mut checked = Collections {
        declarations: file.collections().to_vec(),
        reads: file.names.collection_reads().iter().copied().collect(),
        names: file.names.names.clone(),
        ..Default::default()
    };
    checked.check_windows(file)?;
    if status >= 3 {
        let w = input.writes[status as usize - 3].1;
        return err(
            "type-write-result-name",
            String::from_utf8(plan).unwrap(),
            w.result.as_ref().unwrap().1,
        );
    }
    for c in &file.components {
        checked.component_spans.insert(c.name.clone(), c.span);
    }
    let (flags, owners) = plan.split_at(input.members.len());
    let mut rows = input.members.iter().zip(flags).peekable();
    for (i, c) in file.components.iter().enumerate() {
        checked
            .owners
            .insert((c.span.source_id, c.span.line), c.span);
        while let Some((&(at, _), &flag)) = rows.next_if(|((_, component), _)| *component == i) {
            if flag == 1 {
                checked.owners.insert((at.source_id, at.line), c.span);
            }
        }
    }
    for ((&site, w), owner) in input.writes.into_iter().zip(owners.chunks_exact(4)) {
        let index = u32::from_le_bytes(owner.try_into().unwrap());
        if index == 0 {
            continue;
        }
        let c = &file.components[index as usize - 1];
        if let Some((name, _)) = &w.result {
            checked
                .results
                .entry(c.span)
                .or_default()
                .insert(name.clone(), site);
        }
        checked.writes.insert(site, w.clone());
    }
    if status == 2 {
        for c in &file.components {
            let (p, pool, sites) = register_input::names(c, &checked);
            let (index, message) = ask(k::ct_collections_member, &p, &pool, "", "", "");
            if index != 0 {
                return err("type-write-result-name", message, sites[index as usize - 1]);
            }
            checked.check_bindings(c)?;
        }
    }
    Ok(Some(Box::new(checked)))
}
