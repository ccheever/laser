fn lo_projection_keys(units: &Units) -> Vec<LoKey<'_>> {
    units
        .packages
        .iter()
        .map(|(name, p)| (p.directory.as_str(), Some(name.as_str())))
        .chain(
            units
                .units
                .iter()
                .flat_map(|u| u.paths.iter())
                .map(|p| (p.as_str(), None)),
        )
        .collect()
}
