    fn graphics_declarations(&self) -> (String, Vec<u32>) {
        let mut names = String::new();
        let mut decls = vec![];
        for (name, props) in &self.keyframes {
            let mask = props.iter().fold(0u32, |m, &p| m | (1 << (p as u32)));
            decls.extend([
                u32::try_from(names.len()).expect("graphics length exceeds u32"),
                u32::try_from(name.len()).expect("graphics length exceeds u32"),
                mask,
            ]);
            names.push_str(name);
        }
        (names, decls)
    }

    pub(crate) fn declare_keyframes(&mut self, file: &File) -> Vec<LowerError> {
        let mut errors = vec![];
        let mut theme = vec![];
        let push = |out: &mut Vec<u8>, key: &str, value: &str| {
            out.extend(
                (u32::try_from(key.len()).expect("graphics length exceeds u32")).to_le_bytes(),
            );
            out.extend(
                (u32::try_from(value.len()).expect("graphics length exceeds u32")).to_le_bytes(),
            );
            out.extend(key.as_bytes());
            out.extend(value.as_bytes());
        };
        for entry in &self.theme {
            theme.push(1);
            push(&mut theme, &entry.name, &entry.value);
            theme.push(if entry.slices.is_empty() { 2 } else { 3 });
            push(&mut theme, entry.role.as_deref().unwrap_or(""), "");
        }
        let motion = crate::theme::motion_tokens(&self.cx);
        let mut tokens = vec![];
        for (k, v) in motion {
            push(&mut tokens, k, v)
        }
        let mut site = vec![0; motion.len() + 1];
        for decl in &file.keyframes {
            let (names, decls) = self.graphics_declarations();
            let name = decl.name.as_bytes();
            let mut dst = vec![0; name.len() + 1024];
            let n =
                cl_ffi::cl_svg_frame_duplicate(name, names.as_bytes(), &decls, &mut dst).unwrap();
            if n != 0 {
                errors.push(LowerError {
                    id: "lower-keyframes-duplicate",
                    span: decl.span,
                    message: String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
                });
                continue;
            }
            let mut text = String::new();
            let mut attrs = vec![];
            let mut frames = vec![];
            let mut selectors = vec![];
            let mut spans = vec![];
            for f in &decl.frames {
                selectors.extend_from_slice(&f.selectors);
                for a in &f.attrs {
                    let value = crate::keyframes::constant(&a.value, &file.fns);
                    let raw = value.as_deref().unwrap_or("");
                    attrs.extend([
                        u32::try_from(text.len()).expect("graphics length exceeds u32"),
                        u32::try_from(a.name.len()).expect("graphics length exceeds u32"),
                    ]);
                    text.push_str(&a.name);
                    attrs.extend([
                        u32::try_from(text.len()).expect("graphics length exceeds u32"),
                        u32::try_from(raw.len()).expect("graphics length exceeds u32"),
                        value.is_some() as u32,
                    ]);
                    text.push_str(raw);
                    spans.push(a.span);
                }
                frames.extend([
                    u32::try_from(selectors.len()).expect("graphics length exceeds u32"),
                    u32::try_from(spans.len()).expect("graphics length exceeds u32"),
                ]);
            }
            let mut issues = vec![0; 3 * spans.len()];
            let mut css = vec![];
            let mut messages = vec![];
            let mut tmp = vec![];
            let mut hint = vec![];
            let mut size = 1024 + text.len() + selectors.len() * 8;
            let result = loop {
                for buf in [&mut css, &mut messages, &mut tmp, &mut hint] {
                    buf.resize(size, 0)
                }
                let result = cl_ffi::cl_svg_frames(
                    name,
                    text.as_bytes(),
                    &frames,
                    &selectors,
                    &attrs,
                    &theme,
                    &tokens,
                    &mut site,
                    &mut tmp,
                    &mut hint,
                    &mut issues,
                    &mut messages,
                    &mut css,
                )
                .unwrap();
                if result != u64::MAX {
                    break result;
                }
                size = { let n = size; assert!(n < u32::MAX as usize, "graphics buffer at the u32 limit"); n.saturating_mul(2).max(1).min(u32::MAX as usize) };
            };
            if result >> 32 != 0 {
                let mut start = 0;
                for row in issues[..3 * (result >> 32) as usize].chunks_exact(3) {
                    let id = ["", "lower-keyframes", "lower-keyframe-property"][row[1] as usize];
                    let end = row[2] as usize;
                    errors.push(LowerError {
                        id,
                        message: String::from_utf8(messages[start..end].to_vec()).unwrap(),
                        span: spans[row[0] as usize],
                    });
                    start = end;
                }
                continue;
            }
            css.truncate((result & 0xffff_ffff) as usize);
            let mut frames = vec![0.; 160];
            let mut values = vec![0.; 13056];
            let mut curves = vec![0.; 11 + 2 * css.len()];
            let code = loop {
                let code = cl_ffi::cl_svg_declare_keyframes(
                    name,
                    &css,
                    &mut frames,
                    &mut values,
                    &mut curves,
                    &mut dst,
                )
                .unwrap();
                if code != u64::MAX {
                    break code;
                }
                dst.resize({ let n = dst.len(); assert!(n < u32::MAX as usize, "graphics buffer at the u32 limit"); n.saturating_mul(2).max(1).min(u32::MAX as usize) }, 0);
            };
            dst.truncate((code & 0xffff_ffff) as usize);
            let rendered = String::from_utf8(dst).unwrap();
            let mask = (code >> 32) as u32;
            if mask == 0x80000000 {
                errors.push(LowerError {
                    id: "lower-keyframes",
                    message: rendered,
                    span: decl.span,
                });
            } else {
                self.b.keyframes(&decl.name, &rendered);
                self.keyframes.insert(
                    decl.name.clone(),
                    Property::ALL
                        .into_iter()
                        .filter(|&p| mask & (1 << (p as u32)) != 0)
                        .collect(),
                );
            }
        }
        errors
    }

    pub(crate) fn check_svg(
        &self,
        tag: &str,
        parent_tag: Option<&str>,
        attrs: &[Attr],
    ) -> Result<(), LowerError> {
        let inside = in_svg(self.svg_depth > 0, parent_tag);
        check_svg_attrs_with(tag, inside, attrs, &|a| {
            let phases = cl_ffi::cl_svg_checks(a.name.as_bytes(), timeline_bound(attrs)).unwrap();
            if phases != 0 {
                let (names, decls) = self.graphics_declarations();
                for phase in 0..3 {
                    if phases & (1 << phase) != 0 {
                        graphics_literals(phase, tag, &a.value, &names, &decls)?
                    }
                }
            }
            Ok(())
        })
    }
