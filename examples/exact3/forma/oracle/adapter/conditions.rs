fn condition_bytes<'a>(pairs: impl Iterator<Item=&'a (String, String)>) -> (Vec<u8>, Vec<u32>) {
    let (mut text, mut spans) = (Vec::new(), Vec::new());
    for (k,v) in pairs {
        spans.push(u32::try_from(text.len()).unwrap());
        text.extend_from_slice(k.as_bytes());
        spans.push(u32::try_from(text.len()).unwrap());
        text.extend_from_slice(v.as_bytes());
        spans.push(u32::try_from(text.len()).unwrap());
    }
    (text, spans)
}
pub(crate) fn same_conds(a: &[(String, String)], b: &[(String, String)]) -> bool {
    let (bytes, spans) = condition_bytes(a.iter().chain(b));
    let mut order = vec![0; a.len()+b.len()];
    laser_forma::forma_same_conds(&bytes, &spans, a.len().try_into().unwrap(), &mut order).unwrap()
}
pub(crate) fn conds_key(c: &[(String, String)]) -> Vec<&(String, String)> {
    let (bytes, spans) = condition_bytes(c.iter());
    let mut order = vec![0; c.len()];
    assert!(laser_forma::forma_conds_key(&bytes, &spans, &mut order).unwrap());
    order.into_iter().map(|i| &c[i as usize]).collect()
}
pub(crate) fn param_name(name: &str) -> bool {
    laser_forma::forma_param_name(name.as_bytes()).unwrap()
}
pub(crate) fn role_spelling(name: &str) -> Option<&str> {
    laser_forma::forma_role_spelling(name.as_bytes()).unwrap().then(|| &name[7..])
}
