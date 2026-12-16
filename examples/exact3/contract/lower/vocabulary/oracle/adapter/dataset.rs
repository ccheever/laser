pub(crate) fn project_row<'a>(attrs: impl Iterator<Item = &'a Attr>) -> (Vec<u8>, Vec<u32>) {
    let mut d = Document::default();
    let mut ids = Vec::new();
    let mut bits = Vec::new();
    for a in attrs {
        let id = d.attr(a);
        let numeric = if let Expr::Number(n, _) = &a.value {
            bits.push(n.to_bits());
            1
        } else {
            0
        };
        ids.extend([id, numeric, 0]);
    }
    if !bits.is_empty() {
        let first = d.text.len();
        let available = (u32::MAX as usize).saturating_sub(first);
        d.text.resize(first + (bits.len() * 350).min(available), 0);
        let n = crate::cl_ffi::cl_dataset_numbers(
            &bits,
            u32::try_from(first).unwrap(),
            &mut ids,
            &mut d.text[first..],
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        d.text.truncate(first + n as usize);
    }
    let mut rows = vec![0; ids.len() / 3 * 7];
    let mut scratch = vec![0; d.text.len()];
    assert!(crate::cl_ffi::cl_dataset_project(
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.kinds,
        &d.text,
        &ids,
        &mut scratch,
        &mut rows
    )
    .unwrap());
    (d.text, rows)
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
    let mut scratch = vec![0.; 99 + 2 * value.len()];
    crate::cl_ffi::cl_dataset_transition(value.as_bytes(), &mut scratch).unwrap()
}

fn gesture(value: &str, reason: &mut String) -> bool {
    let s = value.as_bytes();
    let n = (crate::cl_ffi::motion_dsl_capacity(s).unwrap() >> 32) as usize;
    let mut clauses = vec![0.; 121 * n.min(256)];
    let mut edges = vec![0.; 5 * n];
    let mut dst = [0; 1024];
    let len = crate::cl_ffi::cl_dataset_gesture(s, &mut clauses, &mut edges, &mut dst).unwrap();
    *reason = std::str::from_utf8(&dst[..len as usize])
        .unwrap()
        .to_owned();
    len == 0
}

fn shadow(value: &str) -> bool {
    use exact_kernel_style::style::{Color, ColorValue};
    let mut answers = Vec::new();
    let mut range = [0; 2];
    loop {
        match crate::cl_ffi::cl_dataset_shadow(value.as_bytes(), &answers, &mut range).unwrap() {
            0 => return true,
            1 => return false,
            3 => {
                let s = &value[range[0] as usize..range[1] as usize];
                let accepted =
                    ColorValue::parse_light_dark(s).is_some() || Color::parse(s).is_some();
                answers.push(accepted as u8);
            }
            _ => panic!("invalid shadow projection"),
        }
    }
}

/// Validate the text using the K property reader and provider projections.
pub fn part_value(property: &str, value: &str) -> bool {
    let shadow = property == "box-shadow" && shadow(value);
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
                gesture(value, &mut reasons[i])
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

        let mut meta = [0; 4];
        let mut asm = Asm::new();
        let mut depth = locals;
        let mut types = vec![1, 0, 0];
        let mut loans = Vec::new();
        let mut status = crate::cl_ffi::cl_dataset_bindings(
            &text,
            &rows,
            &words,
            &[],
            &mut keys,
            &mut order,
            &mut meta,
        )
        .unwrap();
        let initial = meta;
        while status != 0 {
            assert!(
                matches!(status, 1 | 3),
                "invalid bindings projection {status}"
            );
            let i = meta[2] as usize;
            let a = attrs[i];
            match status {
                1 if meta[3] == 1 => return Err(refused(a).unwrap()),
                1 => return Err(diagnostic(12, "", a, "")),
                3 => (),
                _ => panic!("invalid bindings projection {status}"),
            }
            let offset = meta[3] as usize * 3;
            let before = u32::try_from(self.b.plan().strings.len()).unwrap();
            let key =
                std::str::from_utf8(&keys[order[offset] as usize..order[offset + 1] as usize])
                    .unwrap();
            asm.str(self.b.str(key));
            let ty = crate::expr::compile(self, &mut asm, &a.value, scope, &mut depth)?;
            let id = project_type(&ty, &mut types);
            loans.extend([before, asm.position(), id]);
            status =
                crate::cl_ffi::cl_dataset_typed_resume(&order, &types, 1, id, &mut meta).unwrap();
        }
        // The expression compiler needs the live string IDs and absolute
        // jump positions. Project its resolved ranges into the shared writer.
        let mut strings = Vec::new();
        let mut ends = Vec::new();
        for value in self.b.plan().strings.iter() {
            strings.extend_from_slice(value.as_bytes());
            ends.push(u32::try_from(strings.len()).unwrap());
        }
        let prefix = asm.finish();
        let mut body = vec![0; prefix.len() + 5];
        let mut row = [0; 5];
        assert!(crate::cl_ffi::cl_dataset_write_project(
            &keys, &order, &initial, &strings, &ends, &loans, &types, &prefix, &mut body, &mut row,
        )
        .unwrap());
        let local = &body[row[2] as usize..][..row[3] as usize];
        let code = self.b.code(as_asm(local));
        assert_eq!(self.b.plan().code(code), local);
        bindings.push(BindingsRow {
            kind: match row[0] {
                0 => exact_plan::BindingKind::Prop,
                1 => exact_plan::BindingKind::Style,
                _ => panic!("bad binding kind"),
            },
            id: u16::try_from(row[1]).unwrap(),
            expr: code,
            written: row[4] != 0,
        });
        Ok(())
    }
}

// Only the tag and the child of Option are read by this consumer.
// The checked expression provider retains enum members and entity names.
fn project_type(ty: &Ty, types: &mut Vec<u32>) -> u32 {
    let mut first = 0;
    let tag = match ty {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(t) => {
            first = project_type(t, types);
            7
        }
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    };
    let id = types[1];
    types[1] += 1;
    types.extend([tag, first, 0, 0]);
    id
}

// PlanBuilder accepts only Asm. Convert the writer's typed operands
// verbatim, including resolved absolute PCs. Asm supplies the final Return.
fn as_asm(body: &[u8]) -> Asm {
    use exact_plan::{asm::Arg, bytecode::instructions, Opcode, Operand, StrId};
    let (&last, bytes) = body.split_last().unwrap();
    assert_eq!(last, Opcode::Return as u8);
    let mut asm = Asm::new();
    for instruction in instructions(bytes) {
        let i = instruction.unwrap();
        let args: Vec<_> =
            i.op.operands()
                .iter()
                .zip(i.args)
                .map(|(kind, v)| match kind {
                    Operand::U8 => Arg::U8(v as u8),
                    Operand::U16 => Arg::U16(v as u16),
                    Operand::U32 => Arg::U32(v as u32),
                    Operand::F64 => Arg::F64(i.number),
                    Operand::Enum(_) => Arg::Enum(v as u8),
                    Operand::Idx(_) => Arg::Idx(v as u32),
                    Operand::Str => Arg::Str(StrId(v as u32)),
                })
                .collect();
        asm.op(i.op, &args);
    }
    asm
}
