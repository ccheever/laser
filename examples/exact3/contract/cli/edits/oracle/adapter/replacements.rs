pub(crate) fn apply_replacements(current: &mut String, edits: Vec<TextReplacement>) -> usize {
    let mut bytes=Vec::new();
    let mut rows=Vec::new();
    for edit in edits {
        rows.extend([u32::try_from(edit.start).unwrap_or(u32::MAX),u32::try_from(edit.end).unwrap_or(u32::MAX),
            u32::try_from(bytes.len()).unwrap(),u32::try_from(edit.text.len()).unwrap()]);
        bytes.extend_from_slice(edit.text.as_bytes());
    }
    let mut count=[0];
    let mut order=vec![0;rows.len()/4];
    let mut dst=vec![0;(current.len()+bytes.len()).min(u32::MAX as usize)];
    let n=cli_k::replacements::cli_apply_replacements(current.as_bytes(),&bytes,&rows,&mut order,&mut count,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    if count[0]!=0 { *current=String::from_utf8(dst).unwrap(); }
    count[0] as usize
}
