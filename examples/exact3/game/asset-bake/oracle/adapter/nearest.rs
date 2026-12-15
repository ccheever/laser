pub fn nearest<'a>(word: &str, known: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut data = Vec::new();
    let mut offsets = vec![0];
    let mut row = vec![0];
    for name in known {
        data.extend_from_slice(name.as_bytes());
        offsets.push(u32::try_from(data.len()).unwrap());
        if row.len() <= name.len() {
            row.resize(name.len()+1,0);
        }
    }
    let i = usize::try_from(ab_bridge::ab_nearest(word.as_bytes(), &data, &offsets, &mut row).unwrap()).unwrap();
    if i==0 {return None;}
    Some(String::from_utf8(data[offsets[i-1] as usize..offsets[i] as usize].to_vec()).unwrap())
}
