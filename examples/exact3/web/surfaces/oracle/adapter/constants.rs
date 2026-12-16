pub fn asset(tag: u32) -> Vec<u8> {
    let mut bytes = vec![0; 65536];
    let n = surfaces::web_surfaces_asset(tag, &mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    bytes
}

pub fn limit(tag: u32) -> usize {
    surfaces::web_surfaces_limit(tag).unwrap().try_into().unwrap()
}
