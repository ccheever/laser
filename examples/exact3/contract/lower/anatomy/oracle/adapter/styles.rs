struct SlotInput<'a> {
    styles: Vec<u32>,
    selected: Vec<u32>,
    attrs: Vec<&'a Attr>,
    descriptors: Vec<u32>,
    ids: Vec<u8>,
}

fn slot_input<'a>(file: &'a File, own: &'a [Attr]) -> SlotInput<'a> {
    fn intern(keys: &mut Vec<String>, s: &str) -> u32 {
        let key = keys.iter().position(|k| k == s).unwrap_or_else(|| {
            keys.push(s.into());
            keys.len() - 1
        });
        u32::try_from(key).unwrap()
    }
    let mut names = vec!["font".to_owned()];
    let mut handles = Vec::new();
    let mut layers = Vec::new();
    let mut styles = Vec::new();
    let mut attrs = Vec::new();
    for style in &file.styles {
        attrs.extend(style.attrs.iter());
        styles.extend([intern(&mut handles, &style.name) + 1, u32::try_from(attrs.len()).unwrap()]);
    }
    attrs.extend(own);
    let selected = super::classes(own).into_iter()
        .map(|(name, _)| intern(&mut handles, name) + 1).collect();
    let mut descriptors = Vec::new();
    let mut ids = Vec::new();
    for attr in &attrs {
        let layer = contract_syntax::state::state_of(&attr.name)
            .map_or(0, |(s, _)| intern(&mut layers, &s.to_string()) + 1);
        let start = ids.len();
        ids.extend(super::rows_of(attr).into_iter().map(|id| id as u8));
        descriptors.extend([intern(&mut names, &attr.name), layer,
                            u32::try_from(start).unwrap(), u32::try_from(ids.len()-start).unwrap()]);
    }
    SlotInput {styles, selected, attrs, descriptors, ids}
}
