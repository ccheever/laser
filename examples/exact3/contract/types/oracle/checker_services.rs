// Each arm executes one service on borrowed Rust objects. K chooses
// the next service from its pending operation and the returned count.
fn check_with_sites(
    file: &File,
    (api, mapped): (u32, bool),
    style_attr: fn(&str) -> bool,
    mut strings: Option<Arc<strings::Strings>>,
) -> (
    Result<Checked<'_>, Vec<TypeError>>,
    BTreeMap<Span, HoleInfo>,
) {
    use contract_syntax::inline;
    use ct_ffi::ffi as k;
    let count = |n: usize| u32::try_from(n).unwrap();
    let mut state = [0; 3];
    let mut operation =
        k::ct_checker_begin(&mut state, api, mapped as u32, count(file.components.len())).unwrap();
    let mut types = Types::default();
    let mut failure = None;
    let mut called = std::borrow::Cow::Borrowed(file);
    let mut closed = std::collections::BTreeSet::new();
    let mut expanded = None;
    let mut sink = Sink::default();
    let mut independent = 0;
    let mut errors = Vec::new();
    loop {
        let mut reply = 0;
        match operation {
            1 => match check_declarations(file, strings.take()) {
                Ok(shapes) => types.shapes = shapes,
                Err(e) => {
                    failure = Some(e);
                    reply = 1;
                }
            },
            2 => {
                failure = account::partition(file).err();
                reply = failure.is_some() as u32;
            }
            3 => {
                types.shapes.style_attr = Some(style_attr);
                let ambiguous = inline::calls::ambiguous(file);
                types.shapes.ambiguous = ambiguous.iter().map(|a| a.span).collect();
                let root = &file.components[0];
                let props = root
                    .props
                    .iter()
                    .chain(&root.injects)
                    .map(|p| {
                        p.ty.as_ref()
                            .and_then(|t| types.shapes.resolve(t).ok())
                            .unwrap_or(Ty::Unknown)
                    })
                    .collect();
                types.components.push(ComponentTypes {
                    name: root.name.clone(),
                    props,
                    ..ComponentTypes::default()
                });
                for e in std::mem::take(&mut types.shapes.refused) {
                    sink.push(e);
                }
                for a in &ambiguous {
                    sink.push(TypeError {
                        id: inline::calls::Ambiguous::ID,
                        message: a.message(),
                        span: a.span,
                    });
                }
            }
            4 => posts::check_targets(file, &types.shapes.ambiguous, &mut sink),
            5 => {
                let (value, refused) = inline::calls::expand_file(file);
                called = value;
                for e in refused {
                    sink.push(TypeError {
                        id: e.id,
                        message: e.message,
                        span: e.span,
                    });
                }
            }
            6 => {
                vnext::check_children(&called, &mut types, &mut sink);
                reply = count(sink.errors.len());
            }
            7 => {
                closed = closed::select_unexpanded(&called, &types);
                reply = count(closed.len());
            }
            8..=11 => {
                let (value, refused) = match operation {
                    8 => contract_syntax::expand_checked(&called, false),
                    9 => contract_syntax::expand_checked(&called, true),
                    10 => inline::expand_checked_for_verification(&called),
                    11 => inline::expand_checked_selective(&called, true, &closed),
                    _ => unreachable!(),
                };
                expanded = Some(value);
                for e in refused {
                    sink.push(TypeError {
                        id: e.id,
                        message: e.message,
                        span: e.span,
                    });
                }
            }
            12 => {
                owned::host_rows_by_placement(
                    &called,
                    &types,
                    expanded.as_ref().unwrap(),
                    &mut sink,
                );
                reply = types.shapes.collections.is_some() as u32;
            }
            13 => {
                if let Err(e) = collections::check_placements(
                    types.shapes.collections.as_ref().unwrap(),
                    expanded.as_ref().unwrap(),
                    file,
                ) {
                    sink.push(e);
                    reply = 1;
                }
            }
            14 => sink.surfaces = Some(SurfaceArguments::default()),
            15 => {
                for e in tasks::starts_from_request(expanded.as_ref().unwrap()) {
                    sink.push(e);
                }
                reply = count(called.components.len());
            }
            16 => types.shapes.expanded_comparison = Some(Arc::default()),
            17 => {
                independent =
                    vnext::check_root(file, &mut types, expanded.as_ref().unwrap(), &mut sink)
            }
            18 => types.components[0].surfaces = sink.surfaces.take().unwrap_or_default(),
            19 => enums::check_authored_root(
                &called,
                expanded.as_ref().unwrap(),
                &mut types,
                &mut sink,
            ),
            20 => persist::check(file, &types, expanded.as_ref().unwrap(), &mut sink),
            21 => enums::as_written(&mut types, |types| {
                vnext::check_file(file, types, expanded.as_ref().unwrap(), &mut sink)
            }),
            22 => {
                contract_syntax::hygiene(expanded.as_mut().unwrap(), file);
                reply = count(sink.errors.len());
            }
            23 => {
                errors = uses::prefer_call_sites(
                    std::mem::take(&mut sink.errors).into_vec(),
                    independent,
                    file,
                    &types,
                    expanded.as_ref().unwrap(),
                )
            }
            24 => {
                for e in &mut errors {
                    records::nominal(e, &types.shapes, file);
                }
            }
            25 => {
                return (
                    Ok(Checked {
                        file,
                        types,
                        expanded: expanded.unwrap(),
                    }),
                    sink.holes.into_map(),
                )
            }
            26 => {
                return (
                    Err(vec![TypeError {
                        id: "analyze-no-component",
                        message: "a file needs a component".into(),
                        span: Span::point(1, 1),
                    }]),
                    BTreeMap::new(),
                )
            }
            27 => return (Err(vec![failure.unwrap()]), BTreeMap::new()),
            28 => return (Err(sink.errors.into_vec()), sink.holes.into_map()),
            29 => return (Err(errors), sink.holes.into_map()),
            _ => panic!("invalid checker operation {operation}"),
        }
        operation = k::ct_checker_next(&mut state, operation, reply).unwrap();
    }
}
