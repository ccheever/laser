// Keep both loans alive across gate -> Units::select. In particular,
// never turn the bit matrix back into a Rust map or per-path bools.
pub(crate) struct NamedControls {
    words: Vec<u64>,
    text: Text,
    #[cfg(test)]
    pub(crate) fixture: Option<[(String, Vec<bool>); 1]>,
}

fn port_controls(inputs: &Inputs, units: &Units) -> NamedControls {
    let (catalog, labels, _) = lo_report_catalog(units);
    let mut text = Text::default();
    let mut keys = Vec::new();
    for (path, e) in &inputs.entries {
        keys.extend(text.words([path.as_str(), &e[0], &e[1], &e[4], &e[5]]));
    }
    let mut actions = vec![0; inputs.entries.len()];
    let plan = ffi::lo_receipts_plan(&catalog, &labels, &keys, &text.0, &mut actions).unwrap();
    assert_eq!(plan >> 63, 0);
    let width = plan as u32 as usize;
    let count = (plan >> 32) as usize;
    let mut entries = Vec::with_capacity(count * (5 + 2 * width));
    for (((path, e), key), action) in inputs.entries.iter().zip(keys.chunks_exact(5)).zip(actions) {
        if action == 0 { continue; }
        entries.extend_from_slice(key);
        match action {
            1 => entries.resize(entries.len() + 2 * width, u64::MAX),
            2 => for unit in &units.units {
                for pair in [&e[..2], &e[4..]] {
                    entries.push(text.optional(inputs.reading(units, unit, path, pair, &|_| false)));
                }
            },
            _ => unreachable!(),
        }
    }
    let mut flags = vec![0; width];
    let mut words = vec![0; 2 + count * (1 + width.div_ceil(64))];
    let n = ffi::lo_receipts_changed_readers(&catalog, &entries, &text.0, &mut flags, &mut words).unwrap();
    assert_eq!(n, words.len() as u64);
    NamedControls { words, text, #[cfg(test)] fixture: None }
}

pub(crate) fn select_controls(
    controls: Option<&NamedControls>, changed: &BTreeSet<String>, width: usize,
) -> Vec<u8> {
    let mut names = Text::default();
    let paths = names.words(changed.iter().map(String::as_str));
    let mut decisions = vec![0; paths.len() * (width + 1)];
    let empty = [0, width as u64];
    let (words, text) = controls.map_or((&empty[..], &[][..]), |c| (&c.words[..], &c.text.0[..]));
    let n = ffi::lo_receipts_choose(words, text, &paths, &names.0, width.try_into().unwrap(), &mut decisions).unwrap();
    assert_eq!(n, decisions.len() as u64);
    decisions
}

// table_tests.rs also supplies a literal one-row fixture to the independent
// legacy walk. Preserve the literal for that oracle, separate from gate.
#[cfg(test)]
impl From<[(String, Vec<bool>); 1]> for NamedControls {
    fn from(fixture: [(String, Vec<bool>); 1]) -> Self {
        let (path, hits) = &fixture[0];
        let mut text = Text::default();
        let mut words = vec![1, hits.len() as u64, text.put(path)];
        for chunk in hits.chunks(64) {
            words.push(chunk.iter().enumerate().fold(0, |w, (i, &hit)| w | (u64::from(hit) << i)));
        }
        Self { words, text, fixture: Some(fixture) }
    }
}
