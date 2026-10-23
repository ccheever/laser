pub fn scan_range(prefix: &[Value], bounds: &Bounds, dir: Dir) -> Option<(Vec<u8>, Vec<u8>)> {
    let base = key::encode(prefix);
    let (mut lo, mut hi) = match &bounds.word {
        Some(word) => key::word_range(&base, word),
        None => (base.clone(), key::upper_bound(&base)),
    };
    let with = |value: &Value| {
        let mut extended = prefix.to_vec();
        extended.push(value.clone());
        key::encode(&extended)
    };
    if let Some(value) = &bounds.gte {
        lo = lo.max(with(value));
    }
    if let Some(value) = &bounds.gt {
        lo = lo.max(key::upper_bound(&with(value)));
    }
    if let Some(value) = &bounds.lte {
        hi = hi.min(key::upper_bound(&with(value)));
    }
    if let Some(value) = &bounds.lt {
        hi = hi.min(with(value));
    }
    if let Some(after) = &bounds.after {
        let mut position = prefix.to_vec();
        position.extend(after.iter().cloned());
        let position = key::encode(&position);
        match dir {
            Dir::Asc => lo = lo.max(key::upper_bound(&position)),
            Dir::Desc => hi = hi.min(position),
        }
    }
    if let Some(before) = &bounds.before {
        let mut position = prefix.to_vec();
        position.extend(before.iter().cloned());
        let position = key::encode(&position);
        match dir {
            Dir::Asc => hi = hi.min(position),
            Dir::Desc => lo = lo.max(key::upper_bound(&position)),
        }
    }
    (lo < hi).then_some((lo, hi))
}
