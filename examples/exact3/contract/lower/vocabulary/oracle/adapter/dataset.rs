fn project_row<'a>(attrs: impl Iterator<Item = &'a Attr>) -> (Vec<u8>, Vec<u32>) {
    let mut text = Vec::new();
    let mut rows = Vec::new();
    for a in attrs {
        let start = u32::try_from(text.len()).unwrap();
        text.extend_from_slice(a.name.as_bytes());
        let end = u32::try_from(text.len()).unwrap();
        let kind = match &a.value {
            Expr::Str(s, _) => {
                text.extend_from_slice(s.as_bytes());
                1
            }
            Expr::Number(n, _) => {
                text.extend_from_slice(n.to_string().as_bytes());
                2
            }
            _ => 0,
        };
        rows.extend([
            start,
            end,
            end,
            u32::try_from(text.len()).unwrap(),
            kind,
            a.written as u32,
            2,
        ]);
    }
    (text, rows)
}

fn decode_error(text: &[u8], span: Span) -> LowerError {
    let (id, message) = std::str::from_utf8(text).unwrap().split_once('\0').unwrap();
    LowerError {
        id: crate::vocab::from_schema(id),
        span,
        message: message.to_owned(),
    }
}

fn diagnostic(code: u32, tag: &str, a: &Attr, reason: &str) -> LowerError {
    let literal = if let Expr::Str(s, _) = &a.value {
        s.as_str()
    } else {
        ""
    };
    let mut dst = vec![0; 512 + literal.len() + tag.len() + a.name.len() + reason.len()];
    let n = crate::cl_ffi::cl_dataset_message(
        code,
        tag.as_bytes(),
        a.name.as_bytes(),
        literal.as_bytes(),
        reason.as_bytes(),
        &mut dst,
    )
    .unwrap();
    decode_error(&dst[..n as usize], a.span)
}

fn motion(value: &str) -> bool {
    use exact_motion::{Property, TimingFunction, TransitionProperty, Transitions};
    let Ok(ts) = Transitions::parse(value) else {
        return false;
    };
    let first = ts.0.first();
    crate::cl_ffi::cl_dataset_motion(
        ts.0.len().try_into().unwrap(),
        first.is_some_and(|t| t.property == TransitionProperty::Property(Property::BoxShadow)),
        first.is_some_and(|t| matches!(t.timing, TimingFunction::Easing(_))),
    )
    .unwrap()
}

/// Validate the text using the K property reader and provider projections.
pub fn part_value(property: &str, value: &str) -> bool {
    let shadow =
        property == "box-shadow" && exact_kernel_style::style::BoxShadows::check(value).is_ok();
    let transition = property == "transition" && motion(value);
    crate::cl_ffi::cl_dataset_part_value(property.as_bytes(), value.as_bytes(), shadow, transition)
        .unwrap()
}

impl Lowerer<'_> {
    pub(crate) fn data_row(
        &mut self,
        tag: &str,
        attrs: &[Attr],
        scope: &Scope,
        locals: u16,
        bindings: &mut Vec<BindingsRow>,
        origins: &mut Option<Vec<crate::Origin>>,
    ) {
        let (text, mut rows) = project_row(attrs.iter());
        let mut words = vec![0; attrs.len()];
        let mut errors = vec![0; 2 * (attrs.len() + 1)];
        let mut meta = [0; 3];
        let mut reasons = vec![String::new(); attrs.len()];
        let mut colors: Vec<Option<LowerError>> = attrs.iter().map(|_| None).collect();
        loop {
            match crate::cl_ffi::cl_dataset_data_row(
                tag.as_bytes(),
                &text,
                crate::is_module_tag(tag),
                &rows,
                &mut words,
                &mut errors,
                &mut meta,
            )
            .unwrap()
            {
                0 => break,
                3 => (),
                s => panic!("bad dataset projection {s}"),
            }
            let i = meta[2] as usize;
            let a = &attrs[i];
            let r = &mut rows[i * 7..i * 7 + 7];
            assert_eq!(r[6], 2);
            let value = std::str::from_utf8(&text[r[2] as usize..r[3] as usize]).unwrap();
            r[6] = if let Some((_, property)) = crate::part_colors::declaration(&a.name) {
                colors[i] = self.check_part_colors(property, a, scope).err();
                colors[i].is_none()
            } else if a.name == "gesture" {
                match exact_motion::gesture::parse_gesture_dsl(value) {
                    Ok(_) => true,
                    Err(e) => {
                        reasons[i] = e.to_string();
                        false
                    }
                }
            } else {
                let property = PAINT_PARTS.iter().find(|p| p.0 == a.name).unwrap().2;
                part_value(property, value)
            } as u32;
        }
        for pair in errors[..meta[1] as usize * 2].chunks_exact(2) {
            let i = pair[1] as usize;
            self.errors.push(if pair[0] == 6 {
                colors[i].take().unwrap()
            } else {
                diagnostic(pair[0], tag, &attrs[i], &reasons[i])
            });
        }
        if meta[0] > 0 {
            let selected: Vec<_> = words[..meta[0] as usize]
                .iter()
                .map(|&i| &attrs[i as usize])
                .collect();
            if let Err(e) = self.dataset_bindings(&selected, scope, locals, bindings) {
                self.errors.push(e)
            }
        }
        if meta[2] != 0 {
            if let Some(origins) = origins {
                origins.resize(bindings.len(), crate::Origin::Own(None))
            }
        }
    }

    pub(crate) fn dataset_bindings(
        &mut self,
        attrs: &[&Attr],
        scope: &Scope,
        locals: u16,
        bindings: &mut Vec<BindingsRow>,
    ) -> Result<(), LowerError> {
        let (text, rows) = project_row(attrs.iter().copied());
        let words: Vec<u32> = (0..u32::try_from(attrs.len()).unwrap()).collect();
        let mut keys = vec![0; text.len() + 64 * attrs.len()];
        let mut order = vec![0; 3 * words.len()];
        let mut replies = vec![0; words.len()];
        let mut meta = [0; 4];
        let mut asm = Asm::new();
        let mut depth = locals;
        let mut at = Span::default();
        loop {
            let status = crate::cl_ffi::cl_dataset_bindings(
                &text, &rows, &words, &replies, &mut keys, &mut order, &mut meta,
            )
            .unwrap();
            if status == 0 {
                break;
            }
            let i = meta[2] as usize;
            let a = attrs[i];
            match status {
                1 if meta[3] == 1 => return Err(refused(a).unwrap()),
                1 => return Err(diagnostic(12, "", a, "")),
                3 => (),
                _ => panic!("invalid bindings projection {status}"),
            }
            let offset = meta[3] as usize * 3;
            at = a.span;
            let key =
                std::str::from_utf8(&keys[order[offset] as usize..order[offset + 1] as usize])
                    .unwrap();
            asm.str(self.b.str(key));
            let ty = crate::expr::compile(self, &mut asm, &a.value, scope, &mut depth)?;
            let (inner, delta): (&Ty, u32) = match &ty {
                Ty::Option(t) => (t, 5),
                t => (t, 0),
            };
            replies[i] = match inner {
                Ty::String => delta + 1,
                Ty::Enum(_) => delta + 2,
                Ty::Number => delta + 3,
                Ty::Bool => delta + 4,
                Ty::Unknown => delta + 5,
                _ => 11,
            };
        }
        asm.native_props(crate::expr::members(meta[0] as usize, at)?);
        bindings.push(crate::prop_row(
            PropId::Dataset,
            self.b.code(asm),
            meta[1] != 0,
        ));
        Ok(())
    }
}
