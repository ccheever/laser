pub(super) fn type_font(
    &mut self,
    a: &Attr,
    scope: &Scope,
    locals: u16,
    font: &[FontUse],
    bindings: &mut Vec<BindingsRow>,
) -> Result<bool, LowerError> {
    self.token_bindings(a, scope, locals, font, bindings, forma::Kind::Type)
}

pub(super) fn family_token(
    &mut self,
    a: &Attr,
    scope: &Scope,
    locals: u16,
    bindings: &mut Vec<BindingsRow>,
) -> Result<bool, LowerError> {
    self.token_bindings(a, scope, locals, &[], bindings, forma::Kind::Family)
}

fn token_bindings(
    &mut self,
    a: &Attr,
    scope: &Scope,
    locals: u16,
    font: &[FontUse],
    bindings: &mut Vec<BindingsRow>,
    kind: forma::Kind,
) -> Result<bool, LowerError> {
    let choice = tokens_named(
        &self.cx,
        a,
        kind,
        font,
        &self.declared_fonts,
        self.element_children,
    )?;
    let selected = choice.is_some();
    let rows: Vec<_> = choice.into_iter().flatten().map(|r| r as u8).collect();
    let mut dst = [0; 25];
    let mut reply = 0;
    let mut code = Code::default();
    let mut refusal = None;
    loop {
        let result = cl_ffi::cl_styles_type_bindings(
            kind as u32,
            selected,
            a.written,
            &rows,
            reply,
            code.offset,
            code.len,
            &mut dst,
        )
        .unwrap();
        crate::tags::record("type_bindings");
        assert_ne!(result, u64::MAX);
        for words in dst[..5 * result as u32 as usize].chunks_exact(5) {
            bindings.push(BindingsRow {
                kind: match words[0] {
                    0 => BindingKind::Prop,
                    1 => BindingKind::Style,
                    _ => panic!("invalid binding kind"),
                },
                id: u16::try_from(words[1]).unwrap(),
                expr: Code {
                    offset: words[2],
                    len: words[3],
                },
                written: words[4] != 0,
            });
        }
        reply = match result >> 32 {
            0 => return Ok(false),
            1 => match self.typed_code(&a.value, scope, locals) {
                Ok((value, _)) => {
                    code = value;
                    1
                }
                Err(e) => {
                    refusal = Some(e);
                    2
                }
            },
            2 => {
                code = self.b.constant(&Value::Bool(true));
                3
            }
            3 => return Ok(true),
            4 => return Err(refusal.take().unwrap()),
            _ => panic!("invalid type binding operation"),
        };
    }
}
