pub fn packet(a: usize, b: usize, fields: &[&str]) -> Vec<u8> {
    let mut data = Vec::new();
    let mut end = 12 + fields.len() * 4;
    for n in [fields.len(), a, b] {
        data.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    for f in fields {
        end += f.len();
        data.extend(u32::try_from(end).unwrap().to_le_bytes());
    }
    for f in fields {
        data.extend(f.as_bytes());
    }
    data
}
