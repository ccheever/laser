fn put(dst: &mut Vec<u8>, value: usize) {
    dst.extend(u32::try_from(value).unwrap().to_le_bytes());
}
fn text(dst: &mut Vec<u8>, value: &str) {
    put(dst, value.len());
    dst.extend(value.as_bytes());
}
pub fn wire(reg: &super::SeedRegistry) -> Vec<u8> {
    let mut dst = reg.schema_version.to_le_bytes().to_vec();
    put(&mut dst, reg.retired_seeds.len());
    put(&mut dst, reg.patches.len());
    for s in &reg.retired_seeds {
        text(&mut dst, s);
    }
    for p in &reg.patches {
        text(&mut dst, &p.file);
        put(&mut dst, p.seeds.len());
        for s in &p.seeds {
            text(&mut dst, s);
        }
        put(&mut dst, p.infrastructure as usize);
        text(&mut dst, &p.find);
        text(&mut dst, &p.replace);
    }
    dst
}
