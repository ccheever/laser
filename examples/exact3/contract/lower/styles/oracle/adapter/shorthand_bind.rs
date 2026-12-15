impl Lowerer<'_> {
    pub(super) fn bind_shorthand(
        &mut self,
        a: &Attr,
        scope: &Scope,
        locals: u16,
        font: &[FontUse],
        bindings: &mut Vec<BindingsRow>,
    ) -> Result<(), LowerError> {
        let (text, nodes, _) = crate::tags::project(&a.value);
        let mut plan = [0; 160];
        let mut ids = [0; 16];
        let mut reply = 0;
        let size = loop {
            let result = cl_ffi::cl_styles_bind_shorthand(
                a.name.as_bytes(),
                &text,
                &nodes,
                reply,
                &mut ids,
                &mut plan,
            )
            .unwrap();
            crate::tags::record("bind_shorthand");
            match result >> 32 {
                0 => break result as usize,
                1 => {
                    reply = if self.type_font(a, scope, locals, font, bindings)? {
                        1
                    } else {
                        2
                    }
                }
                _ => panic!("invalid shorthand plan"),
            }
        };
        // Cross-check the binding plan against the separate keyword API.
        if let ("font", Expr::Str(value, _)) = (a.name.as_str(), &a.value) {
            let keyword = match plan[..size].first() {
                Some(1) => Some("inherit"),
                Some(2) => Some("unset"),
                _ => None,
            };
            assert_eq!(keyword, font_clear(value));
        }
        let mut attr: Option<Attr> = None;
        let mut typed = None;
        for cmd in plan[..size].chunks_exact(3) {
            let start = cmd[1] as usize;
            let rows = || {
                ids[start..start + cmd[2] as usize]
                    .iter()
                    .map(|&id| StyleId::ALL[id as usize])
            };
            match cmd[0] {
                1 | 2 => {
                    let keyword = if cmd[0] == 1 { "inherit" } else { "unset" };
                    attr = Some(Attr {
                        value: Expr::Str(keyword.into(), a.value.span()),
                        ..a.clone()
                    });
                }
                3 => {
                    attr = Some(Attr {
                        value: component(&a.value, &a.name, start)?,
                        ..a.clone()
                    })
                }
                4 => typed = Some(self.typed_code(&attr.as_ref().unwrap().value, scope, locals)?),
                5 => values::check_style_value(
                    &self.cx,
                    attr.as_ref().unwrap(),
                    &rows().collect::<Vec<_>>(),
                    &typed.as_ref().unwrap().1,
                    font,
                    scope,
                    &self.types.shapes,
                )?,
                6 => {
                    for row in rows() {
                        bindings.push(crate::style_row(row, typed.as_ref().unwrap().0, a.written));
                    }
                }
                7 => {
                    assert_eq!(start, exact_kernel_style::PropId::FontShorthand as usize);
                    let marked = self.b.constant(&Value::Bool(true));
                    bindings.push(crate::prop_row(
                        exact_kernel_style::PropId::FontShorthand,
                        marked,
                        crate::IMPLIED,
                    ));
                }
                _ => unreachable!(),
            }
        }
        Ok(())
    }
}
