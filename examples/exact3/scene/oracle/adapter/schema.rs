// Immutable JSON row handles. Names and feature values cross unchanged,
// including unknown spellings. Only K compares them and selects a row.
fn span(names:&mut Vec<u8>,v:&Value)->u32 {
    let pos=u32::try_from(names.len()).unwrap();
    let bytes=v.as_str().unwrap_or_default().as_bytes();
    names.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    names.extend(bytes);
    pos
}
fn arguments(table:&Value,mode:u32,flavor:u32)->(Vec<u32>,Vec<u8>) {
    let mut packet=vec![mode,flavor];
    let mut names=vec![];
    for key in VERSIONS {
        let n=table[key].as_u64().unwrap_or_default();
        packet.extend([u32::from(!table[key].is_null()),n as u32,(n>>32) as u32]);
    }
    for key in GROUPS {
        let group=table[key].as_array().unwrap();
        packet.push(group.len() as u32);
        for row in group{
            let width=row["typography_fields"].as_array().map_or(0,Vec::len);
            packet.extend([span(&mut names,&row["name"]),span(&mut names,&row["feature"]),width as u32]);
        }
    }
    (packet,names)
}
