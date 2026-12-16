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
                _ => return Err(unavailable()),
            }
        }
        let (path, (head, end)) = self.map.component_use(use_id).ok_or_else(unavailable)?;
        let (local_head, args) = calls.get(path, head).ok_or_else(unavailable)?;
        let root = graph.root().as_os_str().as_bytes();
        let key = path.as_os_str().as_bytes();
        if k::ses_edit_argument_attribute(&[], &[], property.as_bytes(), root, key, 0, 0).unwrap()
            == -2
        {
            return Err(Refusal::Target(message(2, "")));
        }
        let name = graph.name_at(path).ok_or_else(unavailable)?;
        let (text, file) = &files[path];
        let refusal = |message| {
            let range = byte_range(text, head, end);
            Refusal::TargetAt(
                message,
                exact_diag::Range::in_text(name, text, range.start, range.end),
            )
        };
        let (binding_path, (start, _)) = self.map.node(index).ok_or_else(unavailable)?;
        let (_, source) = files.get(binding_path).ok_or_else(unavailable)?;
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
        let attr = attrs[usize::try_from(ordinal).unwrap() - 1];
        let owned;
        let rows = if property == "testId" {
            &[][..]
        } else {
            owned = edit_styles(property).ok_or_else(|| Refusal::Type(message(3, "")))?;
            owned.as_slice()
        };
        let replacement = match change {
            StyleChange::Set(value) if property == "testId" => Some(value.to_owned()),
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
        let mut span = [0; 2];
        let got = k::ses_edit_argument_origin(
            &p,
            &fields,
            &origins,
            &bytes,
            &written,
            &names,
            property.as_bytes(),
            &view,
            &mut span,
        )
        .unwrap();
        match got {
            -1 => return Err(unavailable()),
            0 => return Err(refusal(message(4, ""))),
            1 => (),
            _ => unreachable!(),
        }
        let prop =
            std::str::from_utf8(&bytes[span[0] as usize..span[0] as usize + span[1] as usize])
                .unwrap();
        let Some(value) = replacement else {
            return Err(refusal(message(5, prop)));
        };
        let (keys, labels) = edit_props(args);
        let selected = k::ses_edit_argument_pick(prop.as_bytes(), &labels, &keys).unwrap();
        if selected == 0 {
            return Err(unavailable());
        }
        let arg = &args[usize::try_from(selected).unwrap() - 1];
        let [tag, child] = edit_tags(&arg.value);
        let previous = match &arg.value {
            Expr::Str(s, _) => s.as_bytes(),
            _ => &[][..],
        };
        let theme = edit_theme(self.plan);
        let replacement = edit_arg_text(|out| {
            k::ses_edit_argument_value(
                property.as_bytes(),
                value.as_bytes(),
                previous,
                &theme,
                &fields[4..],
                tag,
                child,
                out,
            )
            .unwrap()
        })
        .ok_or_else(|| refusal(message(6, prop)))?;
        let (at, last) = file.names.expression(&arg.value).ok_or_else(unavailable)?;
        let cut = byte_range(text, at, last);
        if !k::ses_edit_expected(
            text.as_bytes(),
            expect.unwrap_or_default().as_bytes(),
            cut.start.try_into().unwrap(),
            cut.end.try_into().unwrap(),
            expect.is_some(),
        )
        .unwrap()
        {
            return Err(expectation_refusal(name, text, cut));
        }
        let after = splice(text, cut.clone(), &replacement);
        if !proves_edit(
            text,
            &after,
            &cut,
            &mut file.clone(),
            local_head,
            prop,
            Some(&replacement),
        ) {
            return Err(refusal(message(7, prop)));
        }
        Ok(Some((
            path.into(),
            after,
            changed_lines(text, cut.clone(), &replacement),
            at,
            cut,
        )))
    }
}
