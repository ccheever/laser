fn artifact(files:&BTreeMap<String,Vec<u8>>,digest:bool)->Vec<u8>{
    let flat=file_map::flat(files);
    let mut store=vec![0;flat.len()];
    let mut spans=vec![0;4*files.len()];
    let mut dst=vec![0;if digest {64} else {flat.len()+8*files.len()}];
    let n=lower_abi::web_lower_artifact(&flat,digest,&mut store,&mut spans,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    dst
}
pub fn canonical_artifact_bytes(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    artifact(files,false)
}
pub fn canonical_artifact_digest(files: &BTreeMap<String, Vec<u8>>) -> String {
    String::from_utf8(artifact(files,true)).unwrap()
}
fn sha256_hex(bytes: &[u8]) -> String {
    let mut dst=vec![0;64];
    assert_eq!(lower_abi::web_lower_sha256(bytes,&mut dst).unwrap(),64);
    String::from_utf8(dst).unwrap()
}
