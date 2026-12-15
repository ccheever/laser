fn find(files: &Files, path: &str, seeds: Seeds) -> Result<(usize, Place), Unwritable> {
    let path = canonical_path(path).map_err(|_| Unwritable::Path)?;
    for (file, (_, text)) in files.iter().enumerate() {
        let mut p = [0; 3];
        let tokens = lex(text, &mut Vec::new(), seeds);
        match crate::parse::place(tokens, &path, seeds, &mut p) {
            0 => {
                return Ok((
                    file,
                    (
                        (p[0] as usize, p[1] as usize),
                        [None, Some(""), Some(", ")][p[2] as usize],
                    ),
                ))
            }
            1 => continue,
            2 => return Err(Unwritable::Missing),
            3 => return Err(Unwritable::LeftOut),
            4 => return Err(Unwritable::Grows),
            5 => return Err(Unwritable::Variant),
            6 => return Err(Unwritable::Step),
            _ => unreachable!(),
        }
    }
    Err(Unwritable::Missing)
}
