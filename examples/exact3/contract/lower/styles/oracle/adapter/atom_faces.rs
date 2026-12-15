pub(super) fn bind_atom_faces(
    &mut self,
    attr: &Attr,
    scope: &Scope,
    locals: u16,
    bindings: &mut Vec<BindingsRow>,
) -> Result<(), LowerError> {
    let mut row = [0; 5];
    let mut message = [0; 192];
    let mut reply = 0;
    let mut refusal = None;
    let mut code = Code::default();
    let mut container = 0;
    let mut name = String::new();
    loop {
        let result = cl_ffi::cl_styles_atom_faces(
            container,
            name.as_bytes(),
            attr.written,
            reply,
            code.offset,
            code.len,
            &mut row,
            &mut message,
        )
        .unwrap();
        crate::tags::record("atom_faces");
        match result >> 32 {
            1 => match self.typed_code(&attr.value, scope, locals) {
                Ok((compiled, ty)) => {
                    let (kind, item) = match &ty {
                        Ty::List(t) => (1, &**t),
                        Ty::BoundedList(t, _) => (2, &**t),
                        _ => (0, &ty),
                    };
                    container = kind;
                    if let Ty::Record(record) = item {
                        name.clone_from(record);
                    }
                    code = compiled;
                    reply = 1;
                }
                Err(error) => {
                    refusal = Some(error);
                    reply = 2;
                }
            },
            3 => {
                assert_eq!(row[0], 0);
                assert_eq!(result as u32, 1);
                bindings.push(BindingsRow {
                    kind: BindingKind::Prop,
                    id: u16::try_from(row[1]).unwrap(),
                    expr: Code {
                        offset: row[2],
                        len: row[3],
                    },
                    written: row[4] != 0,
                });
                return Ok(());
            }
            4 => return Err(refusal.unwrap()),
            5 => {
                let (id, message) = std::str::from_utf8(&message[..result as u32 as usize])
                    .unwrap()
                    .split_once('\0')
                    .unwrap();
                assert_eq!(id, "lower-attr-type");
                return err("lower-attr-type", message, attr.span);
            }
            _ => panic!("invalid atomFaces request"),
        }
    }
}
