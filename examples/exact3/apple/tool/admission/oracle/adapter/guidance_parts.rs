// Marshal very long strings as overlapping UTF-8 slices. The pinned key
// table fits in 64 bytes per key (checked against admit.rs in the harness).
// Re-submit the winning key, separated by NUL, so only K selects priority.
fn guidance_parts(raw:&str,chunk:usize)->(Option<String>,Option<String>){
    let mut dst=[0;256];
    let mut staging=Vec::new();
    let mut start=0usize;
    loop {
        let end=raw.floor_char_boundary(start.saturating_add(chunk).min(raw.len()));
        let part=&raw.as_bytes()[start..end];
        let input=if start==0 {part} else {
            staging.extend_from_slice(part);
            &staging
        };
        let n=k::at_format_refusal_guidance(input,&mut dst).unwrap();
        let data=&dst[..usize::try_from(n).unwrap()];
        if end==raw.len() {
            if data.is_empty(){return (None,None)}
            let mut fields=data.split(|&b|b==0).map(|x|String::from_utf8(x.to_vec()).unwrap());
            return (fields.next(),fields.next())
        }
        staging.clear();
        staging.extend_from_slice(data.split(|&b|b==0).next().unwrap());
        staging.push(0);
        start=raw.floor_char_boundary(end-64);
    }
}
