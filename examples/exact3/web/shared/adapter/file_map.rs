//! Host crossing for shared/file_map.lsrk: web's publication file map
//! (`BTreeMap<String, Vec<u8>>`) as the flat list web_files_load reads and
//! web_files_store writes. Per file: path length (u32 LE), path, content
//! length (u32 LE), content. These functions convert and decide nothing.
use std::collections::BTreeMap;

pub type Files = BTreeMap<String, Vec<u8>>;

/// The flat list of `files`, in map order.
pub fn flat(files: &Files) -> Vec<u8> {
    let mut out = Vec::new();
    for (path, content) in files {
        out.extend(u32::try_from(path.len()).expect("path over 4 GiB").to_le_bytes());
        out.extend(path.as_bytes());
        out.extend(u32::try_from(content.len()).expect("file over 4 GiB").to_le_bytes());
        out.extend(content);
    }
    out
}

/// The map a flat list holds. Panics on a list K did not write: a short
/// record or a path that is not UTF-8.
pub fn unflat(mut bytes: &[u8]) -> Files {
    fn take<'a>(bytes: &mut &'a [u8]) -> &'a [u8] {
        let (len, rest) = bytes.split_at(4);
        let len = u32::from_le_bytes(len.try_into().unwrap()) as usize;
        let (item, rest) = rest.split_at(len);
        *bytes = rest;
        item
    }
    let mut files = Files::new();
    while !bytes.is_empty() {
        let path = String::from_utf8(take(&mut bytes).to_vec()).expect("K wrote a UTF-8 path");
        let content = take(&mut bytes).to_vec();
        files.insert(path, content);
    }
    files
}
