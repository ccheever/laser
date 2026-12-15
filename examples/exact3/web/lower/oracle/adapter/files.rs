fn flatten(files: &BTreeMap<String, Vec<u8>>) -> (Vec<u8>, Vec<u32>) {
    let mut store=Vec::new();
    let mut spans=Vec::new();
    for (key, value) in files {
        for part in [key.as_bytes(),value.as_slice()] {
            spans.push(u32::try_from(store.len()).unwrap());
            spans.push(u32::try_from(part.len()).unwrap());
            store.extend_from_slice(part);
        }
    }
    (store,spans)
}
pub fn canonical_artifact_bytes(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let (store,spans)=flatten(files);
    let mut dst=vec![0;store.len()+spans.len()*4];
    let n=lower_abi::web_canonical_artifact_bytes(&store,&spans,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    dst
}
pub fn canonical_artifact_digest(files: &BTreeMap<String, Vec<u8>>) -> String {
    let (store,spans)=flatten(files);
    let mut dst=vec![0;64];
    assert_eq!(lower_abi::web_canonical_artifact_digest(&store,&spans,&mut dst).unwrap(),64);
    String::from_utf8(dst).unwrap()
}
fn sha256_hex(bytes: &[u8]) -> String {
    let mut dst=vec![0;64];
    assert_eq!(lower_abi::web_lower_sha256(bytes,&mut dst).unwrap(),64);
    String::from_utf8(dst).unwrap()
}
