pub(crate) fn selected_site(
    app: &Path,
    selected: exact_session_host::selection::Selected,
    file: String,
    site: &exact_engine_api::Site,
    identity: Option<&exact_session_host::selection::Identity>,
) -> Result<(String, SelectedSite), exact_diag::Diagnostic> {
    let place = Place::at(file, site);
    let mut loan = SiteLoans::capture(&place, &selected, site, identity);
    let mut graph = None;
    let mut revision = None;
    let mut caller = None;
    let mut output = [0; 4];
    let mut step = 0;
    let mut error = None;
    let answer = loop {
        let reply = k::ses_edit_site_step(&loan.words, step, error.is_none(), &mut output).unwrap();
        match reply {
            1 => match Sources::read(app) {
                Ok(src) => graph = Some(src),
                Err(message) => error = Some(message),
            },
            2 => {
                error = graph
                    .as_ref()
                    .unwrap()
                    .verify(&selected.source_revision, &place.file)
                    .err()
            }
            3 => match graph.as_ref().unwrap().resolve(identity.unwrap()) {
                Ok(expected) => loan.at(6, &expected),
                Err(stale) => error = Some(stale.message()),
            },
            4 => {
                revision = graph
                    .as_ref()
                    .unwrap()
                    .file_revision(&place.file)
                    .map(str::to_owned);
                loan.words[16] = u32::from(revision.is_some());
            }
            5 => {
                let instance = site.instance.as_ref().unwrap();
                caller = instance.file.as_ref().and_then(|file| {
                    let revision = graph.as_ref().unwrap().file_revision(file)?;
                    Some(SourceIdentity {
                        place: Place {
                            file: file.clone(),
                            start: instance.source.start,
                            end: instance.source.end,
                        },
                        revision: revision.into(),
                        slice: None,
                    })
                });
                if caller.is_some() {
                    loan.words[18] = 2;
                }
            }
            _ => break reply,
        }
        step = reply as u32;
    };
    let input = error
        .as_deref()
        .or(selected.node.test_id.as_deref())
        .unwrap_or_default();
    let mut buf = vec![0; 128];
    let (kind, message) = loop {
        let size = k::ses_edit_site_text(answer, &loan.words, input.as_bytes(), &mut buf).unwrap();
        if size != -1 {
            let result = u64::try_from(size).unwrap();
            buf.truncate(result as u32 as usize);
            break ((result >> 32) as u32, String::from_utf8(buf).unwrap());
        }
        assert!(buf.len() < u32::MAX as usize);
        buf.resize(buf.len().saturating_mul(2).min(u32::MAX as usize), 0);
    };
    match kind {
        4 | 6 => Err(edit_notice(kind, &message, None)),
        0 => {
            if selected.node.test_id.is_none() {
                selected.node.node.expect("the selected node was verified");
            }
            let component = (output[2] != 0).then(|| {
                (
                    selected.node.site as usize,
                    exact_plan::ComponentUsesId(site.instance.as_ref().unwrap().use_id),
                )
            });
            let call = match output[3] {
                0 => None,
                1 => identity.unwrap().call.clone(),
                2 => caller,
                _ => unreachable!(),
            };
            assert_eq!(output[..2], [loan.words[0], 1]);
            Ok((
                message,
                SelectedSite {
                    place,
                    revision: revision.unwrap(),
                    component,
                    call,
                    held: None,
                },
            ))
        }
        _ => unreachable!(),
    }
}
