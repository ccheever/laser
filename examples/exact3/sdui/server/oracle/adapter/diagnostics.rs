pub fn allowed_fields_for_op(op: &str) -> &'static [&'static str] {
    static CACHE: [std::sync::OnceLock<Vec<&'static str>>; 9] =
        [const { std::sync::OnceLock::new() }; 9];
    let id = ss_bindings::ffi::ss_allowed_fields_index(op.as_bytes()).unwrap();
    let Some(entry) = CACHE.get(id as usize) else {
        return &[];
    };
    entry.get_or_init(|| {
        let mut data = vec![0; 256];
        let n = ss_bindings::ffi::ss_allowed_fields_for_op(op.as_bytes(), &mut data).unwrap();
        data.truncate(n as usize);
        let fields: &'static str = String::from_utf8(data).unwrap().leak();
        fields.split_terminator('|').collect()
    })
}
pub fn is_within_one_edit(a: &str, b: &str) -> bool {
    ss_bindings::ffi::ss_is_within_one_edit(a.as_bytes(), b.as_bytes()).unwrap()
}

pub fn suggest_closest<'a>(
    needle: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<String> {
    let mut data = String::new();
    let sizes: Vec<u32> = candidates
        .into_iter()
        .map(|s| {
            data.push_str(s);
            u32::try_from(s.len()).unwrap()
        })
        .collect();
    let v =
        ss_bindings::ffi::ss_suggest_closest(needle.as_bytes(), data.as_bytes(), &sizes).unwrap();
    if v == u64::MAX {
        return None;
    }
    let p = v as u32 as usize;
    Some(data[p..p + (v >> 32) as usize].to_owned())
}

pub fn format_did_you_mean(suggestion: Option<String>) -> Option<String> {
    let s = suggestion?;
    let mut bytes = vec![0; s.len() + 16];
    let n = ss_bindings::ffi::ss_format_did_you_mean(s.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(n as usize);
    Some(String::from_utf8(bytes).unwrap())
}

pub fn suggest_field(op: &str, unknown_key: &str) -> Option<String> {
    let mut bytes = vec![0; 192];
    let n = ss_bindings::ffi::ss_suggest_field(op.as_bytes(), unknown_key.as_bytes(), &mut bytes)
        .unwrap();
    if n == 0 {
        return None;
    }
    bytes.truncate(n as usize);
    Some(String::from_utf8(bytes).unwrap())
}

pub fn widget_schema_card() -> String {
    let mut bytes = vec![0; 1500];
    let n = ss_bindings::ffi::ss_widget_schema_card(&mut bytes).unwrap();
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}
