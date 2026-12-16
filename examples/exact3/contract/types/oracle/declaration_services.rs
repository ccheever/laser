// Indices over the syntax input use the same first-match directory as
// lexical frames. The two payload words are unused for a name probe.
struct DeclarationNames {
    text: Vec<u8>,
    words: Vec<u32>,
}
impl DeclarationNames {
    fn new<'a>(names: impl Iterator<Item = &'a str>) -> Self {
        use ct_ffi::ffi as k;
        let mut text = Vec::new();
        let entries: Vec<_> = names
            .flat_map(|name| [frame::key(&mut text, name), 0, 0, 0])
            .collect();
        let mut words = Vec::new();
        if !entries.is_empty() {
            let n = k::ct_frame_space((entries.len() / 4).try_into().unwrap()).unwrap();
            words.resize(n as usize, 0);
            assert_eq!(k::ct_frame_new(&mut words, 0, &text, &entries), Ok(0));
            assert_eq!(k::ct_frame_prepare(&mut words, &text), Ok(0));
        }
        Self { text, words }
    }
    fn declare(&self, kind: u32, index: usize, name: &str, reserved: bool, data: bool) -> u32 {
        use ct_ffi::ffi as k;
        let first = k::ct_frame_find(&self.words, &self.text, 0, name.as_bytes()).unwrap();
        let code = k::ct_decl_name(
            kind,
            index.try_into().unwrap(),
            first,
            reserved as u32,
            data as u32,
        )
        .unwrap();
        assert_ne!(code, 0);
        code
    }
}
fn declaration_text(code: u32, a: &str, b: &str, c: &str) -> String {
    let mut data = vec![0; 2 * a.len() + b.len() + c.len() + 128];
    let n = ct_ffi::ffi::ct_decl_text(code, a.as_bytes(), b.as_bytes(), c.as_bytes(), &mut data)
        .unwrap();
    assert!(n > 0 && n as usize <= data.len());
    data.truncate(n as usize);
    String::from_utf8(data).unwrap()
}

/// Resolve shared declarations, including modules without a root component.
pub fn check_declarations(
    file: &File,
    strings: Option<Arc<strings::Strings>>,
) -> Result<Shapes, TypeError> {
    use ct_ffi::ffi as k;
    let mut shapes = Shapes {
        strings,
        track_list_maxima: list_maximum::declared_in(file),
        ..Shapes::default()
    };
    let shape_names = DeclarationNames::new(file.shapes.iter().map(|s| s.name.as_str()));
    let fn_names = DeclarationNames::new(file.fns.iter().map(|f| f.name.as_str()));
    let n = |size: usize| u32::try_from(size).unwrap();
    let mut cursor = 0u64;
    loop {
        cursor = k::ct_decl_next(
            (cursor >> 32) as u32,
            cursor as u32,
            n(file.shapes.len()),
            n(file.enums.len()),
            n(file.fns.len()),
        )
        .unwrap();
        let i = cursor as u32 as usize;
        match cursor >> 32 {
            1 => {
                let actions = || {
                    file.components
                        .iter()
                        .flat_map(|c| c.actions.iter().map(move |a| (c, a)))
                };
                let names = DeclarationNames::new(actions().map(|(_, a)| a.name.as_str()));
                for (j, (c, a)) in actions().enumerate() {
                    match names.declare(0, j, &a.name, false, false) {
                        1 => {
                            shapes.actions.insert(a.name.clone(), c.name.clone());
                        }
                        2 => (),
                        _ => panic!("invalid action declaration"),
                    }
                }
                shadows::declare(file, &mut shapes);
                shapes.sounds = file.sounds.iter().map(|s| s.source.clone()).collect();
                shapes.effects = file
                    .modules
                    .iter()
                    .filter(|m| m.kind == contract_syntax::ModuleKind::Send && m.answers.is_none())
                    .map(|m| m.name.clone())
                    .collect();
            }
            2 => routes::declare(file, &mut shapes)?,
            3 => selection::declare(&mut shapes),
            4 => geometry::declare(&mut shapes),
            5 => decorations::declare(&mut shapes),
            6 => failure::declare(&mut shapes),
            7 => {
                let s = &file.shapes[i];
                let code =
                    shape_names.declare(1, i, &s.name, shapes.map.contains_key(&s.name), false);
                if code != 1 {
                    return err(
                        "type-duplicate-shape",
                        declaration_text(code, &s.name, "", ""),
                        s.span,
                    );
                }
                shapes.map.insert(s.name.clone(), Vec::new());
                shapes.declared.insert(s.name.clone());
            }
            8 => tagged_enums::register_names(file, &mut shapes)?,
            9 => check_shape_cycles(file, &shapes)?,
            10 => tagged_enums::declare(file, &mut shapes)?,
            11 => {
                let s = &file.shapes[i];
                let mut fields = Vec::with_capacity(s.fields.len());
                for f in &s.fields {
                    let holder = declaration_text(10, &f.name, &s.name, "");
                    fields.push((f.name.clone(), shapes.resolve_value(&f.ty, &holder)?));
                }
                shapes.map.insert(s.name.clone(), fields);
            }
            12 => selection::declare_host_shapes(&mut shapes),
            13 => shapes.measure_shapes(),
            14 => {
                let s = &file.shapes[i];
                shapes.bounded(&Ty::Record(s.name.clone()), s.span)?;
            }
            15 => {
                let d = &file.enums[i];
                shapes.bounded(&Ty::TaggedEnum(d.name.clone()), d.span)?;
            }
            16 => shapes.collections = collections::declare(file, &shapes)?,
            17 => shapes.refused = collections::unheld_fields(file, &shapes),
            18 => static_data::declare(file, &mut shapes)?,
            19 => {
                let f = &file.fns[i];
                let reserved = k::ct_records_is_record_call(
                    f.name.as_bytes(),
                    shapes.declared.contains(&f.name) as u32,
                    0,
                )
                .unwrap();
                let code = fn_names.declare(
                    2,
                    i,
                    &f.name,
                    reserved,
                    shapes.static_data.contains_key(&f.name),
                );
                if code != 1 {
                    let id = match code {
                        5 => "type-fn-shape-name",
                        6 => "type-duplicate-data",
                        7 => "type-duplicate-fn",
                        _ => panic!("invalid function declaration"),
                    };
                    return err(id, declaration_text(code, &f.name, "", ""), f.span);
                }
                let mut params = Vec::with_capacity(f.params.len());
                for p in &f.params {
                    let Some(t) = &p.ty else {
                        return err(
                            "type-fn-param",
                            declaration_text(8, &p.name, &f.name, ""),
                            p.span,
                        );
                    };
                    let holder = declaration_text(11, &p.name, &f.name, "");
                    params.push(shapes.resolve_value(t, &holder)?);
                }
                let ret = shapes.resolve_value(&f.ret, &declaration_text(12, &f.name, "", ""))?;
                shapes.fns.insert(f.name.clone(), (params, ret));
            }
            20 => {
                let f = &file.fns[i];
                let (params, ret) = &shapes.fns[&f.name];
                let mut scope = Scope::default();
                scope.push(
                    f.params
                        .iter()
                        .enumerate()
                        .map(|(j, p)| (p.name.clone(), Ref::Local(n(j)), params[j].clone()))
                        .collect(),
                );
                let t = infer(&f.body, &scope, &shapes)?;
                if !checks::accepts_expr(ret, &f.body, &t, &scope, &shapes) {
                    return err(
                        "type-fn-return",
                        declaration_text(9, &f.name, &ret.to_string(), &t.to_string()),
                        f.body.span(),
                    );
                }
            }
            21 => checks::check_function_cycles(file)?,
            22 => return Ok(shapes),
            _ => panic!("invalid declaration cursor"),
        }
    }
}
