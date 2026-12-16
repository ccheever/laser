fn edit_arg_text(mut write: impl FnMut(&mut [u8]) -> i64) -> Option<String> {
    let mut out = vec![0; 128];
    loop {
        match write(&mut out) {
            -1 => {
                assert!(out.len() < u32::MAX as usize);
                out.resize(out.len().saturating_mul(2).min(u32::MAX as usize), 0);
            }
            -2 => return None,
            n => {
                out.truncate(n.try_into().unwrap());
                return Some(String::from_utf8(out).unwrap());
            }
        }
    }
}
impl Compiled<'_> {
    pub(super) fn argument_edit(
        &self,
        graph: &Sources,
        files: &SourceFiles<'_>,
        calls: &Calls<'_>,
        (index, use_id): (usize, ComponentUsesId),
        property: &str,
        change: StyleChange<&str>,
        expect: Option<&str>,
    ) -> Result<Option<(PathBuf, String, Vec<String>, Span, Range<usize>)>, Refusal> {
        use std::os::unix::ffi::OsStrExt;
        let message = |reason, prop: &str| {
            edit_arg_text(|out| {
                k::ses_edit_argument_error(reason, property.as_bytes(), prop.as_bytes(), out)
                    .unwrap()
            })
            .unwrap()
        };
        let unavailable = || Refusal::Target(message(1, ""));
        let (p, bytes) = edit_views(self.plan);
        let mut view = vec![0; 64];
        loop {
            let size = k::ses_edit_argument_view(&p, index as u32, use_id.0, &mut view).unwrap();
            match size {
                -1 => {
                    assert!(view.len() < u32::MAX as usize);
                    view.resize(view.len().saturating_mul(2).min(u32::MAX as usize), 0);
                }
                n if n > 0 => {
                    view.truncate(n.try_into().unwrap());
                    break;
                }
                _ => {
                    view.clear();
                    break;
                }
            }
        }
        let site = (!view.is_empty())
            .then(|| self.map.component_use(use_id))
            .flatten();
        let local = site.and_then(|(path, (head, _))| calls.get(path, head));
        let path = site.map_or(Path::new(""), |(path, _)| path);
        let public = site.and_then(|(path, _)| graph.name_at(path));
        let binding = site
            .and_then(|_| self.map.node(index))
            .and_then(|(path, (start, _))| files.get(path).map(|(_, source)| (source, start)));
        let root = graph.root().as_os_str().as_bytes();
        let key = path.as_os_str().as_bytes();
        let reason = k::ses_edit_mounted_site(
            root,
            key,
            !view.is_empty(),
            site.is_some(),
            local.is_some(),
            public.is_some(),
            binding.is_some(),
        )
        .unwrap();
        if reason != 0 {
            return Err(Refusal::Target(message(reason, "")));
        }
        let (_, (head, end)) = site.unwrap();
        let (local_head, args) = local.unwrap();
        let name = public.unwrap();
        let (text, file) = &files[path];
        let (source, start) = binding.unwrap();
        let refusal = |message| {
            let mut range = [0; 4];
            assert!(k::ses_edit_argument_range(
                text.as_bytes(),
                head.line,
                head.col,
                end.line,
                end.end_col,
                &mut range
            )
            .unwrap());
            Refusal::TargetAt(
                message,
                exact_diag::Range {
                    file: name.to_owned(),
                    start: range[0] as usize,
                    end: range[1] as usize,
                    line: range[2] as usize,
                    column: range[3] as usize,
                },
            )
        };
        let (attrs, records, names) = edit_attrs(source);
        let ordinal = k::ses_edit_argument_attribute(
            &records,
            &names,
            property.as_bytes(),
            root,
            key,
            start.line,
            start.col,
        )
        .unwrap();
        if ordinal == 0 {
            return Ok(None);
        }
        let attr = attrs[ordinal as u32 as usize - 1];
        let raw = ordinal >> 32 == 1;
        let owned;
        let rows = if raw {
            &[][..]
        } else {
            owned = edit_styles(property).ok_or_else(|| Refusal::Type(message(3, "")))?;
            owned.as_slice()
        };
        let replacement = match change {
            StyleChange::Set(value) if raw => Some(value.to_owned()),
            StyleChange::Set(value) => Some(literal(property, rows, value)?),
            StyleChange::Remove => None,
        };
        let written: Vec<_> = self
            .plan
            .bindings
            .iter()
            .map(|b| u8::from(b.written))
            .collect();
        let mut fields = vec![attr.span.line, attr.span.col];
        fields.extend(edit_tags(&attr.value));
        fields.extend(rows.iter().map(|r| r.bit()));
        let (origins, names) = edit_origin(self.map, index, rows);
        let info = edit_argument_rows(file, text, args);
        let theme = edit_theme(self.plan);
        let mut job = [0; 7];
        let mut work = vec![0; args.len() * 4];
        let mut token = vec![0; 128];
        let mut after = vec![0; text.len() + 128];
        let mut diff = vec![0; 256];
        fn grow(dst: &mut Vec<u8>) {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
        }
        let reply = loop {
            match k::ses_edit_argument_prepare(
                &p,
                &fields,
                &origins,
                &view,
                &bytes,
                &written,
                &names,
                property.as_bytes(),
                replacement.as_deref().unwrap_or_default().as_bytes(),
                &theme,
                &info,
                text.as_bytes(),
                expect.unwrap_or_default().as_bytes(),
                replacement.is_some(),
                expect.is_some(),
                &mut job,
                &mut work,
                &mut token,
                &mut after,
            )
            .unwrap()
            {
                -1 => {
                    assert!(work.len() < u32::MAX as usize);
                    work.resize(work.len().saturating_mul(2).min(u32::MAX as usize), 0);
                }
                -2 => grow(&mut token),
                -3 => grow(&mut after),
                1 => return Err(unavailable()),
                n => break u32::try_from(n).unwrap(),
            }
        };
        let prop = std::str::from_utf8(&bytes[job[0] as usize..job[0] as usize + job[1] as usize])
            .unwrap();
        let cut = job[3] as usize..job[4] as usize;
        match reply {
            8 => return Err(expectation_refusal(name, text, cut)),
            9 => (),
            reason => return Err(refusal(message(reason, prop))),
        }
        let (at, _) = file.names.expression(&args[job[2] as usize].value).unwrap();
        after.truncate(job[6] as usize);
        let after = String::from_utf8(after).unwrap();
        let replacement = std::str::from_utf8(&token[..job[5] as usize]).unwrap();
        let proved = proof_requests(
            1,
            &mut file.clone(),
            &after,
            local_head,
            prop,
            Some(replacement),
        );
        loop {
            match k::ses_edit_argument_finish(text.as_bytes(), &token, &job, proved, &mut diff)
                .unwrap()
            {
                -7 => return Err(refusal(message(7, prop))),
                -1 => grow(&mut diff),
                size => {
                    diff.truncate(usize::try_from(size).unwrap());
                    break;
                }
            }
        }
        let lines = std::str::from_utf8(&diff)
            .unwrap()
            .split_terminator('\n')
            .map(str::to_owned)
            .collect();
        Ok(Some((path.into(), after, lines, at, cut)))
    }
}
