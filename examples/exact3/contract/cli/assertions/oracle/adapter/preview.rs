pub fn previews_json(file: &File) -> serde_json::Value {
    let (rows,text)=preview_input(file);
    let mut keys=vec![0;rows.len()/24];
    let mut dst=vec![0;256];
    loop {
        let n=cli_k::cli_previews_json(&rows,&text,&mut keys,&mut dst).unwrap();
        if n == -1 {
            dst.resize(crate::vnext::grow_loan(dst.len(),0),0);
            continue;
        }
        return serde_json::from_slice(&dst[..usize::try_from(n).unwrap()]).unwrap();
    }
}
