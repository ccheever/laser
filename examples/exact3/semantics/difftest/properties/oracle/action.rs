pub(crate) fn action_of(line: &str) -> Option<String> {
    let v = crate::dt_ffi::dt_property_action(line.as_bytes()).unwrap();
    (v != 0).then(|| line[(v >> 32) as usize..v as u32 as usize].to_owned())
}
