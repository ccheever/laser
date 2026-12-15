// Project typed fields into a borrowed payload. External error types
// outside the save wire protocol use their own Display implementation.
fn save_message(error: &LoadError) -> Option<String> {
    use LoadError::*;
    let relation;
    let (code, x, y, name): (u32, u64, u64, &str) = match error {
        NotASave => (1, 0, 0, ""),
        Version { saved } => (2, *saved as u64, 0, ""),
        Decode(DecodeError::End { at }) => (3, *at as u64, 0, ""),
        Decode(DecodeError::Invalid { at, what }) => (4, *at as u64, 0, *what),
        Chance { saved, current } => (5, *saved, *current, ""),
        UnknownStorage { id, storage } => (6, *id, *storage as u64, ""),
        DuplicateResource { id } => (7, *id, 0, ""),
        ContentSection { id } => (8, *id, 0, ""),
        DuplicateCapability { name } => (9, 0, 0, name),
        UnknownComponent { id } => (10, *id, 0, ""),
        UnknownResource { id } => (11, *id, 0, ""),
        UnknownCapability { name } => (12, 0, 0, name),
        ResourceClass {
            name,
            saved_content,
            ..
        } => (13, *saved_content as u64, 0, name),
        Mismatch {
            what,
            saved,
            current,
        } => (14, *saved as u64, *current as u64, what),
        ContentMismatch {
            name,
            saved,
            current,
            ..
        } => (15, *saved, *current, name),
        Links { entity, rule } => {
            relation = format!("{entity}: {rule}");
            (16, 0, 0, relation.as_str())
        }
        Decode(DecodeError::UnknownVariant { ty, tag }) => (17, *ty, *tag as u64, ""),
        Decode(_) | Content(_) | Registration(_) => return None,
    };
    let mut dst = vec![0; name.len() + 256];
    let n = crate::ks::gc_saves_message(code, x, y, name.as_bytes(), &mut dst).unwrap() as usize;
    assert!(n <= dst.len());
    dst.truncate(n);
    Some(String::from_utf8(dst).unwrap())
}
