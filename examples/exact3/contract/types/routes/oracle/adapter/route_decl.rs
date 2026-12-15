#[path = "decl_input.rs"]
mod decl_input;
fn decl_request(raw: &decl_input::Decl) -> (u32, Vec<u8>) {
    let mut workspace = vec![0; 64];
    let mut dst = vec![0; 256];
    loop {
        let result = k::ct_routes_declare(
            &raw.p,
            raw.pool.as_bytes(),
            b"",
            b"",
            b"",
            &mut workspace,
            &mut dst,
        )
        .unwrap();
        if result == u64::MAX {
            dst.resize(dst.len() * 2, 0);
            workspace.resize(workspace.len() * 2, 0);
            continue;
        }
        dst.truncate(result as u32 as usize);
        return ((result >> 32) as u32, dst);
    }
}
fn route_records(shapes: &mut Shapes, table: &exact_route::Table) {
    for i in 0.. {
        let (code, msg) = ask(k::ct_routes_record, &[i], "", "", "", "");
        if code == 0 {
            return;
        }
        let mut items = msg.split(' ');
        let name = items.next().unwrap().to_string();
        let mut fields = vec![];
        match code {
            1 => {
                while let Some(field) = items.next() {
                    let ty = match items.next().unwrap() {
                        "n" => Ty::Number,
                        "s" => Ty::String,
                        t if t.starts_with('*') => Ty::List(Box::new(Ty::Record(t[1..].into()))),
                        t => Ty::Record(t.strip_prefix('@').unwrap().into()),
                    };
                    fields.push((field.into(), ty));
                }
            }
            2 => {
                let (_, bytes) = route_request(table, 2, 0, "");
                let mut rest = &bytes[..];
                while !rest.is_empty() {
                    let size = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
                    fields.push((
                        String::from_utf8(rest[4..4 + size].to_vec()).unwrap(),
                        Ty::String,
                    ));
                    rest = &rest[4 + size..];
                }
            }
            _ => unreachable!(),
        }
        shapes.map.insert(name, fields);
    }
}
pub(super) fn declare(file: &File, shapes: &mut Shapes) -> Result<(), TypeError> {
    let mut v = decl_input::Decl::new(file, shapes);
    let (code, mask) = decl_request(&v);
    if code == 0 {
        return Ok(());
    }
    let r = file.routes.as_ref().unwrap();
    if code == 1 {
        return err(
            "analyze-routes-not-root",
            String::from_utf8(mask).unwrap(),
            r.span,
        );
    }
    assert_eq!(code, 2);
    let mut t = table(r);
    assert_eq!(t.routes.len(), mask.len());
    for (entry, closed) in t.routes.iter_mut().zip(mask) {
        entry.allowed_values = (closed != 0).then(Vec::new);
    }
    check_table(r, &t)?;
    for item in &mut t.routes {
        item.allowed_values = None;
    }
    v.p[0] = 2;
    let (id, mut data) = decl_request(&v);
    let end = data.len() - (2 + 3 * r.rows.len()) * 4;
    let mut words = data[end..]
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()));
    let site = words.next().unwrap() as usize;
    let flags = words.next().unwrap();
    if flags & 1 != 0 {
        shapes.route_slot = Some(r.slot.clone())
    }
    for item in &r.rows {
        let mask = words.next().unwrap();
        if mask & 1 != 0 {
            shapes
                .route_components
                .insert(item.component.clone().unwrap());
        }
        if mask & 2 != 0 {
            shapes.route_tabs.insert(item.name.clone());
        }
        for x in &item.path_params[..words.next().unwrap() as usize] {
            shapes
                .route_param_kinds
                .insert((item.name.clone(), x.name.clone()), x.kind.clone());
        }
        for x in &item.query_params[..words.next().unwrap() as usize] {
            shapes
                .route_query_kinds
                .insert((item.name.clone(), x.name.clone()), x.kind.clone());
        }
    }
    if id != 0 {
        data.truncate(end);
        let mut msg = String::from_utf8(data).unwrap();
        let label = match id {
            3 => "route-shell",
            4 => {
                msg = file.unknown_component_message(&msg);
                "syntax-unknown-component"
            }
            5 => "route-guard-pending-pure",
            6 => "route-param-type",
            7 => "route-split-modal",
            8 => "route-split-leaf",
            9 => "route-split-depth",
            10 => "route-split-width",
            11 => "route-split-field",
            12 => "route-split-empty",
            13 => "route-detents",
            14 => "route-window-policy",
            15 => "route-pattern",
            16 => "route-guard-target",
            17 => "route-guard-target-params",
            18 => "route-guard-static-render",
            19 => "route-guard-cycle",
            20 => "route-redirect",
            21 => "type-shape-reserved",
            _ => unreachable!(),
        };
        return err(label, msg, v.sites[site]);
    }
    if flags & 4 != 0 {
        t.routes.push(exact_route::Route {
            name: "notfound".into(),
            pattern: String::new(),
            parent: None,
            tab: false,
            notfound: true,
            allowed_values: None,
        });
    }
    if flags & 2 != 0 {
        route_records(shapes, &t);
        shapes.routes = Some(t)
    }
    Ok(())
}
