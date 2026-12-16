// Refuse an unrepresentable frame before copying any large field.
fn put(dst: &mut Vec<u8>, value: usize) -> Option<()> {
    if dst.len() > u32::MAX as usize - 4 {
        return None;
    }
    dst.extend(u32::try_from(value).ok()?.to_le_bytes());
    Some(())
}
fn text(dst: &mut Vec<u8>, value: &str) -> Option<()> {
    put(dst, value.len())?;
    if value.len() > u32::MAX as usize - dst.len() {
        return None;
    }
    dst.extend(value.as_bytes());
    Some(())
}
pub fn wire(reg: &super::SeedRegistry) -> Option<Vec<u8>> {
    let mut dst = reg.schema_version.to_le_bytes().to_vec();
    put(&mut dst, reg.retired_seeds.len())?;
    put(&mut dst, reg.patches.len())?;
    for s in &reg.retired_seeds {
        text(&mut dst, s)?;
    }
    for p in &reg.patches {
        text(&mut dst, &p.file)?;
        put(&mut dst, p.seeds.len())?;
        for s in &p.seeds {
            text(&mut dst, s)?;
        }
        put(&mut dst, p.infrastructure as usize)?;
        text(&mut dst, &p.find)?;
        text(&mut dst, &p.replace)?;
    }
    Some(dst)
}
