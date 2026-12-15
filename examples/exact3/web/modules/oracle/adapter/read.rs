pub(crate) fn read(manifest: Option<&Value>, plan: &exact_plan::Plan) -> Result<Self, String> {
    let kind = match manifest {
        None => 0,
        Some(Value::Object(_)) => 1,
        _ => 2,
    };
    let rows: Vec<_> = manifest
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .collect();
    let lengths: Vec<u32> = rows
        .iter()
        .map(|(_, v)| v.as_str().map_or(0, |s| s.len().try_into().unwrap()))
        .collect();
    let (keys, ends) = crate::kw::table(rows.iter().map(|(name, _)| name.as_str()));
    let (surfaces, offsets) = crate::kw::table(plan.surfaces.iter().map(|s| plan.str(s.name)));
    let mut selected = vec![0; rows.len()];
    let count = crate::kw::k::web_world_manifest(
        kind,
        &keys,
        &ends,
        &lengths,
        &surfaces,
        &offsets,
        &mut selected,
    )
    .unwrap();
    if count == -3 {
        return Err("worlds needs an object keyed by surface name".into());
    }
    if count <= -5 {
        return Err(format!(
            "World {}: declare a non-empty crate name",
            rows[(-5 - count) as usize].0
        ));
    }
    let names = selected[..count as usize]
        .iter()
        .map(|&i| rows[i as usize].0.clone())
        .collect();
    Ok(Self {
        names,
        ..Self::default()
    })
}
