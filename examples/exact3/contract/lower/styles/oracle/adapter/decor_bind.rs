pub(super) fn bind_decorations(
    &mut self,
    tag: &str,
    attr: &Attr,
    scope: &Scope,
    locals: u16,
    bindings: &mut Vec<BindingsRow>,
) -> Result<(), LowerError> {
    let mut reply = 0;
    let mut code = Code::default();
    let mut refusal = None;
    let mut record = String::new();
    let mut message = [0; 160];
    let mut row = [0; 5];
    loop {
        let result = cl_ffi::cl_styles_decor_bind(
            tag.as_bytes(),
            record.as_bytes(),
            attr.written,
            reply,
            code.offset,
            code.len,
            &mut row,
            &mut message,
        )
        .unwrap();
        crate::tags::record("decor_bind");
        let op = result >> 32;
        if matches!(op, 2 | 3) {
            assert_eq!(result as u32, 1);
            assert_eq!(row[0], 0);
            bindings.push(BindingsRow {
                kind: BindingKind::Prop,
                id: u16::try_from(row[1]).unwrap(),
                expr: Code {
                    offset: row[2],
                    len: row[3],
                },
                written: row[4] != 0,
            });
        }
        let request = match op {
            1 => self.typed_code(&attr.value, scope, locals),
            2 => {
                let table = crate::lower_decor_k::table(
                    &self.decorations,
                    &self.decoration_scopes,
                    attr.span.source_id,
                );
                let value = Expr::Str(Value::Object(table).to_string(), attr.span);
                self.typed_code(&value, scope, locals)
            }
            3 => return Ok(()),
            4 => return Err(refusal.unwrap()),
            5 => {
                let (id, detail) = std::str::from_utf8(&message[..result as u32 as usize])
                    .unwrap()
                    .split_once('\0')
                    .unwrap();
                let id = match id {
                    "lower-decoration-field" => "lower-decoration-field",
                    "lower-attr-type" => "lower-attr-type",
                    _ => panic!("invalid decoration binding diagnostic"),
                };
                return err(id, detail, attr.span);
            }
            _ => panic!("invalid decoration binding request"),
        };
        match request {
            Ok((compiled, ty)) => {
                code = compiled;
                record = if let Ty::Record(name) = ty {
                    name
                } else {
                    String::new()
                };
                reply = op as u32;
            }
            Err(error) => {
                refusal = Some(error);
                reply = 3;
            }
        }
    }
}
