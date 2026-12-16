fn edit_location_error(
    code: i64,
    file: &str,
    id: &str,
    detail: Option<&str>,
    first: u32,
    end: u32,
) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = k::ses_edit_location_text(
            code,
            file.as_bytes(),
            id.as_bytes(),
            detail.unwrap_or_default().as_bytes(),
            detail.is_some(),
            first,
            end,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

fn edit_match_site(
    graph: &Sources,
    files: &SourceFiles<'_>,
    site: Option<(&Path, (Span, Span))>,
    place: &Place,
    revision: Option<&str>,
) -> bool {
    let mapped = site.and_then(|(path, (a, b))| {
        let name = graph.name_at(path)?;
        let range = byte_range(files.get(path)?.0, a, b);
        let current = match revision {
            Some(_) => graph.file_revision(&place.file)?,
            None => "",
        };
        Some((
            name,
            current,
            [
                place.start,
                place.end,
                range.start.try_into().unwrap(),
                range.end.try_into().unwrap(),
            ],
        ))
    });
    let (name, current, bounds) = match &mapped {
        Some((name, current, bounds)) => (*name, *current, bounds.as_slice()),
        None => ("", "", &[][..]),
    };
    k::ses_edit_mapped_site(
        place.file.as_bytes(),
        name.as_bytes(),
        revision.unwrap_or_default().as_bytes(),
        current.as_bytes(),
        bounds,
        revision.is_some(),
    )
    .unwrap()
}

fn locate_in_with<'a>(
    app: &Path,
    selection: StyleTarget<'_>,
    property: &str,
    value: impl Into<StyleChange<&'a str>>,
    overlays: &[(PathBuf, String)],
    design: Option<(&Path, &str)>,
    host: Option<&str>,
) -> Result<Edit, Refusal> {
    use std::os::unix::ffi::OsStrExt;
    let StyleTarget {
        test_id,
        place,
        expect,
        revision,
        component,
        call,
    } = selection;
    let value = value.into();
    let (app, entry, overlays, graph) = edit_open(app, overlays, host)?;
    let compile_error = |error| compile_refusal(error, &app, host);
    let mut row = [0; 9];
    row[0] = u32::from(place.is_some());
    row[1] = u32::from(component.is_some());
    row[2] = u32::from(call.is_some());
    row[3] = u32::from(revision.is_some());
    let current = place.and_then(|p| graph.file_revision(&p.file));
    let selected_file = place.map_or("", |p| p.file.as_str());
    let mut index = [0];
    let read = k::ses_edit_locate(
        0,
        &row,
        revision.unwrap_or_default().as_bytes(),
        current.unwrap_or_default().as_bytes(),
        current.is_some(),
        false,
        &[],
        &mut index,
    )
    .unwrap();
    if read < 0 {
        return Err(Refusal::Compile(edit_location_error(
            read,
            selected_file,
            "",
            None,
            0,
            0,
        )));
    }
    assert_eq!(read, 1);
    let mut parsed_files = Vec::new();
    let mut targets = Targets::default();
    let mut selected = None;
    for (name, path, text) in graph.contracts() {
        let parsed = text.map(parse);
        let action = k::ses_edit_read_file(
            place.is_some(),
            selected_file.as_bytes(),
            name.as_bytes(),
            text.is_some(),
            parsed.as_ref().is_some_and(Result::is_ok),
        )
        .unwrap();
        if action < 0 {
            let why = parsed.and_then(Result::err);
            return Err(Refusal::Compile(edit_location_error(
                action,
                name,
                "",
                why.as_ref().map(Refusal::message),
                0,
                0,
            )));
        }
        let file = parsed.unwrap().unwrap();
        let before = text.unwrap();
        match action {
            1 => targets.read(path, &file, test_id),
            2 => {
                selected = declaration_at(before, &file, place.unwrap())
                    .map(|head| (path.to_owned(), head))
            }
            3 => (),
            _ => unreachable!(),
        }
        parsed_files.push((path.to_owned(), (before, file)));
    }
    let files = SourceFiles::capture(parsed_files);
    let public_name = |path: &Path| graph.name_at(path).unwrap();
    let compile_before = || {
        let mut session = contract::CompileSession::new();
        let sources = files.iter().collect::<Vec<_>>();
        let count = u32::try_from(sources.len()).unwrap();
        let mut previous = 0;
        let mut sent = 0;
        let mut result: Option<Result<_, contract::CompileError>> = None;
        loop {
            let code = k::ses_edit_before(
                count,
                sent,
                previous,
                design.is_some(),
                result.as_ref().is_some_and(Result::is_err),
            )
            .unwrap();
            previous = code as u32;
            match previous {
                1 => {
                    let (path, (text, _)) = sources[(code >> 32) as usize];
                    session.set_contract_overlay(path.clone(), *text);
                    sent += 1;
                }
                2 => {
                    let (path, text) = design.unwrap();
                    session.set_design_overlay(Some((path.to_owned(), text.into())));
                }
                3 => result = Some(session.compile_path_mapped(&entry)),
                4 => return Ok(result.unwrap().unwrap()),
                5 => return Err(compile_error(result.unwrap().err().unwrap())),
                _ => unreachable!(),
            }
        }
    };
    let mut build = None;
    let cache = std::cell::OnceCell::new();
    let calls = || cache.get_or_init(|| Calls::new(&files, || {}));
    let mut explicit: Option<Target> = None;
    let mut edited = None;
    let mut reply = false;
    let mut step = 1;
    let mut components = vec![];
    let (path, head) = loop {
        row[4] = targets.literal.len().try_into().unwrap();
        row[5] = targets.computed.len().try_into().unwrap();
        row[6] = u32::from(build.is_some());
        let implicit = explicit.as_ref().and_then(|t| t.component);
        row[7] = u32::from(implicit.is_some());
        row[8] = u32::from(selected.is_some());
        let target = || component.or(implicit).unwrap();
        let action =
            k::ses_edit_locate(step, &row, &[], &[], false, reply, &components, &mut index)
                .unwrap();
        match action {
            2 => {
                build = Some(compile_before()?);
                let (plan, map) = build.as_ref().unwrap();
                let compiled = Compiled { plan, map };
                let slots = IdSlots::new(&compiled, &files);
                edit_retain(&mut targets, &compiled, test_id, &slots);
                compiled.component_targets(calls(), &files, test_id, &slots, &mut targets);
                components = targets
                    .computed
                    .iter()
                    .map(|t| u8::from(t.component.is_some()))
                    .collect();
            }
            3 => {
                explicit = Some(
                    std::mem::take(&mut targets)
                        .only(test_id, |path| public_name(path).to_owned())?,
                )
            }
            4 => build = Some(compile_before()?),
            5 => {
                let caller = call.unwrap();
                reply = edit_match_site(
                    &graph,
                    &files,
                    build.as_ref().unwrap().1.component_use(target().1),
                    &caller.place,
                    Some(&caller.revision),
                );
            }
            6 => {
                reply = edit_match_site(
                    &graph,
                    &files,
                    build.as_ref().unwrap().1.node(target().0),
                    place.unwrap(),
                    None,
                )
            }
            7 => {
                let (plan, map) = build.as_ref().unwrap();
                edited = Compiled { plan, map }.argument_edit(
                    &graph,
                    &files,
                    calls(),
                    target(),
                    property,
                    value.clone(),
                    expect,
                )?;
                reply = edited.is_some();
            }
            8 => {
                selected =
                    build
                        .as_ref()
                        .unwrap()
                        .1
                        .node(target().0)
                        .and_then(|(path, (head, _))| {
                            let file = &files.get(path)?.1;
                            element_at(file, head.line as usize, head.col as usize)
                                .map(|local| (path.to_owned(), local))
                        });
            }
            9 => break selected.unwrap(),
            12 => {
                let (path, after, diff, at, cut) = edited.unwrap();
                let before = files[&path].0.to_owned();
                let mut loan = [0; 2];
                assert!(k::ses_edit_publish(
                    before.as_bytes(),
                    after.as_bytes(),
                    cut.start.try_into().unwrap(),
                    cut.end.try_into().unwrap(),
                    true,
                    &[],
                    &[],
                    &mut loan
                )
                .unwrap());
                let argument_replacement =
                    Some(after[loan[0] as usize..loan[1] as usize].to_owned());
                return Ok(Edit {
                    path,
                    before,
                    after,
                    diff,
                    at,
                    cut,
                    entry,
                    overlays,
                    argument_replacement,
                    declaration: None,
                    sources: graph,
                });
            }
            13 => {
                let t = explicit.unwrap();
                break (t.path, t.head);
            }
            -4 => {
                let t = &targets.computed[index[0] as usize];
                let text = files[&t.path].0;
                let range = byte_range(
                    text,
                    t.head,
                    t.argument.as_ref().map_or(t.head, |(_, end)| *end),
                );
                let name = t.argument.as_ref().map(|(name, _)| name.as_str());
                return Err(Refusal::TargetAt(
                    edit_location_error(-4, "", test_id, name, 0, 0),
                    exact_diag::Range::in_text(public_name(&t.path), text, range.start, range.end),
                ));
            }
            -8..=-5 => {
                let (start, end) = place.map_or((0, 0), |p| (p.start, p.end));
                return Err(Refusal::Target(edit_location_error(
                    action,
                    selected_file,
                    "",
                    None,
                    start,
                    end,
                )));
            }
            _ => unreachable!(),
        }
        step = action as u32;
    };
    let words = EditRemoval::new(&files[&path].1);
    let name = public_name(&path);
    match k::ses_edit_admit(
        app.as_os_str().as_bytes(),
        path.as_os_str().as_bytes(),
        &words.names,
        property.as_bytes(),
        &words.nodes,
        &edit_span_words(head),
        &words.attrs,
        build.is_some(),
    )
    .unwrap()
    {
        -9 => {
            return Err(Refusal::Target(edit_location_error(
                -9, name, test_id, None, head.line, head.col,
            )))
        }
        10 => build = Some(compile_before()?),
        11 => (),
        _ => unreachable!(),
    }
    let compiled = build.as_ref().map(|(plan, map)| Compiled { plan, map });
    let (before, file) = files.into_file(&path).unwrap();
    let extent = file.names.extents.get(&head).copied().map(edit_span_words);
    let (after, diff, at, cut) = apply_to(
        before,
        file,
        head,
        test_id,
        property,
        value,
        compiled.as_ref().map(|c| (c, path.as_path())),
        expect.map(|s| (name, s)),
    )?;
    let mut loan = [0; 2];
    assert!(k::ses_edit_publish(
        before.as_bytes(),
        after.as_bytes(),
        cut.start.try_into().unwrap(),
        cut.end.try_into().unwrap(),
        false,
        &edit_span_words(head),
        extent.as_ref().map_or(&[], |span| span.as_slice()),
        &mut loan
    )
    .unwrap());
    let declaration = Some(Place {
        file: name.into(),
        start: loan[0],
        end: loan[1],
    });
    Ok(Edit {
        path,
        before: before.into(),
        after,
        diff,
        at,
        cut,
        argument_replacement: None,
        declaration,
        entry,
        overlays,
        sources: graph,
    })
}

fn edit_retain(targets: &mut Targets, compiled: &Compiled<'_>, id: &str, slots: &IdSlots) {
    let rows = &mut targets.computed;
    let flags: Vec<_> = rows
        .iter()
        .map(|t| u8::from(compiled.excludes_id(&t.path, t.head, id, slots)))
        .collect();
    let mut kept = vec![0; rows.len()];
    let n: usize = k::ses_edit_retain(&flags, &mut kept)
        .unwrap()
        .try_into()
        .unwrap();
    for (dst, src) in kept[..n].iter().enumerate() {
        rows.swap(dst, *src as usize);
    }
    rows.truncate(n);
}
