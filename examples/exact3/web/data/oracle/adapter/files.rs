// Unsorted input rows cross in original order, before any map insertion.
fn file_row(rows:&mut Vec<u8>,path:&str,content:&[u8]) {
    for field in [path.as_bytes(),content] {
        rows.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
        rows.extend(field);
    }
}
fn data_files(current:&[u8],incoming:&[u8])->Inputs {
    let mut dst=vec![0;(current.len()+incoming.len()).min(u32::MAX as usize)];
    let n=k::web_data_files(current,incoming,&mut dst).unwrap();
    file_map::unflat(&dst[..usize::try_from(n).unwrap()])
}
