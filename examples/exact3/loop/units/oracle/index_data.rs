type LoKey<'a> = (&'a str, Option<&'a str>);

fn lo_index_pack(units: &Units, keys: &[LoKey<'_>]) -> (Vec<u64>, String) {
    let mut text = String::new();
    let mut words = Vec::with_capacity(2 * keys.len());
    for &(path, owner) in keys {
        words.push((text.len() as u64) << 32 | path.len() as u64);
        text.push_str(path);
        words.push(match owner {
            Some(name) => 2 | ((units.inputs.contains_key(name) as u64) << 2),
            None => 1,
        });
    }
    (words, text)
}
