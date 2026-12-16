fn lend(data: &mut Vec<u8>, value: &[u8]) -> u64 {
    let span = ((data.len() as u64) << 32) | value.len() as u64;
    data.extend_from_slice(value);
    span
}

pub(crate) fn digest<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> String {
    let mut data = vec![];
    let spans: Vec<_> = parts.into_iter().map(|p|lend(&mut data,p)).collect();
    let mut scratch=vec![0;data.len()+8*spans.len()];
    let mut dst=vec![0;64];
    assert_eq!(crate::inventory::lo_inventory_digest(&data,&spans,&mut scratch,&mut dst).unwrap(),64);
    String::from_utf8(dst).unwrap()
}

pub(crate) fn content_key(inputs: &Inputs, names: &BTreeSet<String>, identity: &str) -> String {
    let mut data=vec![];
    let mut entries=vec![];
    for name in names {
        entries.push(lend(&mut data,name.as_bytes()));
        entries.push(inputs.get(name).map_or(u64::MAX,|i|lend(&mut data,i.fingerprint.as_bytes())));
    }
    let mut scratch=vec![0;identity.len()+names.len()*64];
    let mut absent=vec![0;data.len()+22];
    let mut dst=vec![0;64];
    assert_eq!(crate::inventory::lo_inventory_content(identity.as_bytes(),&data,&entries,&mut scratch,&mut absent,&mut dst).unwrap(),64);
    String::from_utf8(dst).unwrap()
}
