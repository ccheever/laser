fn lo_time_data(unit: &Unit) -> (Vec<u64>, Vec<u64>, String, usize) {
    let mut keys = Vec::new();
    let mut text = String::new();
    let mut longest = 0;
    for word in &unit.paths {
        keys.push((text.len() as u64) << 32 | word.len() as u64);
        text.push_str(word);
    }
    let mut commands = Vec::new();
    for word in std::iter::once(&unit.check)
        .chain(unit.prepare.iter())
        .chain(unit.build_prepare.iter())
        .chain(unit.tool_build.iter())
        .chain(unit.requires.iter())
    {
        commands.push((text.len() as u64) << 32 | word.len() as u64);
        text.push_str(word);
        longest = longest.max(word.len());
    }
    (keys, commands, text, longest)
}
