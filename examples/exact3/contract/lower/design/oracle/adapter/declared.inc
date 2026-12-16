
// Path equality in Rust uses components. Preserve the OS bytes of each
// component and the sign of times on either side of the Unix epoch.
fn design_files(files:&[FontFile])->Vec<u8> {
    let mut out=Vec::new();
    for (source,resolved,size,time) in files {
        for path in [source,resolved] {
            out.extend((path.components().count() as u64).to_le_bytes());
            for component in path.components() {
                let bytes=component.as_os_str().as_encoded_bytes();
                out.extend((bytes.len() as u64).to_le_bytes());
                out.extend(bytes);
            }
        }
        out.extend(size.to_le_bytes());
        match time {
            None=>out.push(0),
            Some(t)=>{
                let (tag,d)=match t.duration_since(std::time::UNIX_EPOCH) {
                    Ok(d)=>(1,d),Err(e)=>(2,e.duration())
                };
                out.push(tag);
                out.extend(d.as_secs().to_le_bytes());
                out.extend(d.subsec_nanos().to_le_bytes());
            }
        }
    }
    out
}

pub(super) fn design_declarations(before:&Declared, current:&Declared)
    -> (u32,Vec<u8>,Vec<u32>,Vec<u32>,Vec<u8>,Vec<u8>) {
    let mut names=Vec::new();
    let mut rows=Vec::new();
    let mut faces=Vec::new();
    for (name,font) in before.fonts.iter().chain(current.fonts.iter()) {
        names.extend_from_slice(name.as_bytes());
        faces.extend(font.faces.iter().map(|&(w,i)| (u32::from(w)<<1)|u32::from(i)));
        rows.extend([u32::try_from(names.len()).unwrap(),font.stack.0,u32::try_from(faces.len()).unwrap()]);
    }
    (before.fonts.len().try_into().unwrap(),names,rows,faces,design_files(&before.files),design_files(&current.files))
}
