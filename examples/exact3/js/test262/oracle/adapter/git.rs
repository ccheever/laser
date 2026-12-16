fn git_span<'a>(s: &'a str, op: u32, name: &str) -> Option<&'a str> {
    let r = crate::ffi::t262_git(s.as_bytes(), op, name.as_bytes()).unwrap();
    (r != u64::MAX).then(|| &s[(r >> 32) as usize..r as u32 as usize])
}
fn head(root: &Path) -> Result<Option<String>, String> {
    let dot = root.join(".git");
    let Ok(meta) = std::fs::metadata(&dot) else {
        return Ok(None);
    };
    let git = if meta.is_dir() {
        dot
    } else {
        let text = std::fs::read_to_string(&dot).map_err(|e| format!("{}: {e}", dot.display()))?;
        root.join(
            git_span(&text, 1, "").ok_or_else(|| format!("{} names no gitdir", dot.display()))?,
        )
    };
    let unresolved = |why: &str| format!("the checkout's HEAD ({}) {why}", git.display());
    let text = std::fs::read_to_string(git.join("HEAD")).map_err(|e| unresolved(&e.to_string()))?;
    let Some(name) = git_span(&text, 2, "") else {
        return Ok(Some(git_span(&text, 0, "").unwrap().into()));
    };
    let common = std::fs::read_to_string(git.join("commondir"))
        .map(|s| git.join(git_span(&s, 0, "").unwrap()))
        .unwrap_or_else(|_| git.clone());
    for dir in [&git, &common] {
        if let Ok(s) = std::fs::read_to_string(dir.join(name)) {
            return Ok(Some(git_span(&s, 0, "").unwrap().into()));
        }
    }
    let packed = std::fs::read_to_string(common.join("packed-refs")).unwrap_or_default();
    git_span(&packed, 3, name)
        .map(|s| Some(s.into()))
        .ok_or_else(|| unresolved(&format!("names {name}, which resolves to no commit")))
}
