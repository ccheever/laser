pub fn clean_relative(rel: &str) -> Result<PathBuf, StampError> {
    let mut bytes = vec![0; rel.len()];
    match crate::ast::ast_clean(rel.as_bytes(), &mut bytes).unwrap() {
        -1 => Err(StampError::new(
            "stamp.path-escape",
            format!("path `{rel}` escapes its root directory"),
        )),
        -2 => Err(StampError::new(
            "stamp.invalid-path",
            format!("path `{rel}` names no file"),
        )),
        n => Ok(std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()])
            .unwrap()
            .into()),
    }
}
pub fn join_confined(root: &Path, rel: &Path) -> Result<PathBuf, StampError> {
    let mut cur = root.to_path_buf();
    for c in rel.components() {
        let (kind, link) = match c {
            Component::Normal(part) => {
                cur.push(part);
                (
                    0,
                    fs::symlink_metadata(&cur).is_ok_and(|m| m.file_type().is_symlink()),
                )
            }
            Component::CurDir => (1, false),
            _ => (2, false),
        };
        match crate::ast::ast_component(kind, link).unwrap() {
            0 | 1 => {}
            2 => {
                return Err(StampError::new(
                    "stamp.path-escape",
                    format!("unsafe relative component in `{}`", rel.display()),
                ))
            }
            3 => {
                return Err(StampError::new(
                    "stamp.symlink-refused",
                    format!("symlink refused at `{}`", cur.display()),
                ))
            }
            _ => unreachable!(),
        }
    }
    Ok(cur)
}
