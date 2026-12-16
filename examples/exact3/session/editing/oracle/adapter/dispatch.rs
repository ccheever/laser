fn edit_mapping(
    session: &mut contract::CompileSession,
    entry: &Path,
    path: PathBuf,
    mut texts: Option<Vec<(PathBuf, String)>>,
    design: Option<(&Path, &str)>,
) -> Result<exact_session_host::CompiledStyle, contract::CompileError> {
    let fresh = texts.is_some();
    let mut previous = 0;
    let mut reply: Option<Result<_, Vec<contract::CompileError>>> = None;
    loop {
        let errors = reply.as_ref().and_then(|r| r.as_ref().err());
        let next = k::ses_edit_dispatch(
            fresh,
            design.is_some(),
            previous,
            errors.is_some(),
            errors.map_or(0, |e| e.len().try_into().unwrap()),
        )
        .unwrap();
        previous = next as u32;
        let arg = next >> 32;
        match previous {
            1 => session.set_contract_overlays(texts.take().unwrap()),
            2 => {
                let (p, text) = design.unwrap();
                session.set_design_overlay(Some((p.to_owned(), text.into())));
            }
            3 => reply = Some(session.compile_path_mapped_with_omissions(entry, arg != 0)),
            4 => {
                return Ok(exact_session_host::CompiledStyle::new(
                    path,
                    reply.unwrap().unwrap(),
                ))
            }
            5 => return Err(reply.unwrap().err().unwrap().remove(arg as usize)),
            _ => panic!("compiler refused with a diagnostic"),
        }
    }
}

pub fn mapped_with_design(
    edit: &Edit,
    design: Option<(&Path, &str)>,
) -> Result<exact_session_host::CompiledStyle, contract::CompileError> {
    compile(edit, true, |entry, texts| {
        mapped_source_with_design(entry, edit.path.clone(), texts, design)
    })
}

pub fn mapped(edit: &Edit) -> Result<exact_session_host::CompiledStyle, contract::CompileError> {
    mapped_with_design(edit, None)
}

pub fn mapped_source_with_design(
    entry: &Path,
    path: PathBuf,
    texts: Vec<(PathBuf, String)>,
    design: Option<(&Path, &str)>,
) -> Result<exact_session_host::CompiledStyle, contract::CompileError> {
    edit_mapping(
        &mut contract::CompileSession::new(),
        entry,
        path,
        Some(texts),
        design,
    )
}

pub fn mapped_source(
    entry: &Path,
    path: PathBuf,
    texts: Vec<(PathBuf, String)>,
) -> Result<exact_session_host::CompiledStyle, contract::CompileError> {
    mapped_source_with_design(entry, path, texts, None)
}

pub fn mapped_source_in(
    session: &mut contract::CompileSession,
    entry: &Path,
    path: PathBuf,
) -> Result<exact_session_host::CompiledStyle, contract::CompileError> {
    edit_mapping(session, entry, path, None, None)
}
