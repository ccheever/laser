fn face_data(font: &[FontUse], declared: &BTreeMap<String, DeclaredFont>) -> Vec<u8> {
    let mut bytes = vec![];
    let mut add = |tag: u8, name: &str, f: &DeclaredFont| {
        bytes.push(tag);
        bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend(u32::try_from(f.faces.len()).unwrap().to_le_bytes());
        for &(weight, italic) in &f.faces {
            bytes.extend(weight.to_le_bytes());
            bytes.push(u8::from(italic));
        }
    };
    for u in font {
        add(u.italic.map_or(0, |i| 1 + u8::from(i)), "", &u.font);
    }
    for (name, f) in declared {
        add(3, name, f);
    }
    bytes
}
